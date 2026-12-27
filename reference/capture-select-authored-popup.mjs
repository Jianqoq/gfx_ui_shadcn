import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["select-authored-popup.html"] },
  server: { host: "127.0.0.1", port: 4342, strictPort: true, watch: null, ws: false },
})

async function settled(page) {
  await page.getByTestId("popup").waitFor()
  await page.evaluate(async () => {
    await document.fonts.ready
    const before = document.querySelector('[data-testid="popup"]')
    for (const animation of before.getAnimations()) animation.finish()
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
  })
}

async function read(page) {
  return page.getByTestId("popup").evaluate(popup => {
    const list = popup.querySelector('[role="listbox"]')
    const box = popup.getBoundingClientRect()
    const mark = popup.querySelector('[data-testid="mark"]').getBoundingClientRect()
    const active = document.activeElement
    return {
      box: [box.x, box.y, box.width, box.height],
      mark: [mark.x - box.x, mark.y - box.y, mark.width, mark.height],
      tag: popup.tagName, role: popup.getAttribute("role"), author: popup.dataset.author,
      slot: popup.dataset.slot, side: popup.dataset.side, align: popup.dataset.align,
      alignTrigger: popup.dataset.alignTrigger, state: JSON.parse(popup.dataset.renderState),
      controlsList: document.querySelector('[data-testid="trigger"]').getAttribute("aria-controls") === list.id,
      focused: active?.closest('[role="option"]')?.textContent ?? null,
      focusWithin: popup.contains(active),
      scroll: Math.max(list.scrollTop, popup.scrollTop), wheels: Number(popup.dataset.wheels ?? 0),
    }
  })
}

async function readFocus(page) {
  return page.getByTestId("popup").evaluate(popup => {
    const active = document.activeElement
    return {
      focused: active === popup ? "popup" : active?.closest('[role="option"]')?.textContent ?? "outside",
      highlighted: popup.querySelector('[role="option"][data-highlighted]')?.textContent ?? null,
    }
  })
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const aligned of [false, true]) {
    const page = await browser.newPage({ viewport: { width: 620, height: 360 }, deviceScaleFactor: 1 })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const url = new URL("http://127.0.0.1:4342/select-authored-popup.html")
    url.search = new URLSearchParams({ style, mode, align: String(aligned) })
    await page.goto(url.toString(), { waitUntil: "networkidle" })
    await page.mouse.move(594, 344)
    await page.getByTestId("trigger").focus()
    await page.keyboard.press("ArrowDown")
    await settled(page)
    const initial = await read(page)
    const mounted = await page.getByTestId("popup").elementHandle()
    assert.equal(initial.tag, "SECTION")
    assert.equal(initial.role, "presentation")
    assert.equal(initial.state.side, aligned ? "none" : "bottom")
    assert.equal(initial.state.open, true)
    assert.equal(initial.controlsList, true)
    assert.equal(initial.focused, "00")
    const [x, y, width, height] = initial.box
    await page.mouse.move(x + width / 2, y + height / 2)
    await settled(page)
    const focus = { hover: await readFocus(page) }
    await page.mouse.wheel(0, 40)
    await page.waitForFunction(() => {
      const popup = document.querySelector('[data-testid="popup"]')
      return Number(popup.dataset.wheels) === 1 && Math.max(popup.scrollTop, popup.querySelector('[role="listbox"]').scrollTop) > 0
    })
    await settled(page)
    focus.stationaryWheel = await readFocus(page)
    await page.mouse.move(594, 344)
    await settled(page)
    focus.leave = await readFocus(page)
    const wheel = await read(page)
    await page.evaluate(() => document.dispatchEvent(new Event("select-popup-rename")))
    await page.waitForFunction(() => document.querySelector('[data-testid="popup"]').dataset.author === "updated")
    const rename = await read(page)
    assert.equal(rename.author, "updated")
    assert.equal(rename.scroll, wheel.scroll)
    const states = { initial, wheel, rename, focus }
    if (!aligned) {
      await page.evaluate(() => document.dispatchEvent(new Event("select-popup-flip")))
      await page.waitForFunction(() => document.querySelector('[data-testid="popup"]').dataset.side === "top")
      await settled(page)
      states.flipped = await read(page)
      assert.equal(states.flipped.state.side, "top")
    }
    assert(await mounted.evaluate(node => node === document.querySelector('[data-testid="popup"]')))
    await page.keyboard.press("ArrowDown")
    await settled(page)
    focus.keyboard = await readFocus(page)
    const returned = await read(page)
    const [rx, ry, rw, rh] = returned.box
    await page.mouse.move(rx + rw / 2, ry + rh / 2)
    await settled(page)
    await page.keyboard.press("ArrowDown")
    await settled(page)
    focus.keyboardBeforeWheel = await readFocus(page)
    const before = await read(page)
    await page.mouse.wheel(0, 40)
    await page.waitForFunction(prior => {
      const popup = document.querySelector('[data-testid="popup"]')
      return Number(popup.dataset.wheels) === 2 && Math.max(popup.scrollTop, popup.querySelector('[role="listbox"]').scrollTop) > prior
    }, before.scroll)
    await settled(page)
    focus.keyboardWheel = await readFocus(page)
    assert.deepEqual(focus.keyboardWheel, focus.keyboardBeforeWheel)
    await page.mouse.move(rx + rw / 2 + 1, ry + rh / 2)
    await settled(page)
    focus.pointerAgain = await readFocus(page)
    await page.keyboard.press("Escape")
    await page.waitForFunction(() => document.activeElement?.dataset.testid === "after")
    states.finalFocus = await page.evaluate(() => document.activeElement.dataset.testid)
    assert.deepEqual(errors, [])
    reports.push({ style, mode, aligned, states })
    await page.close()
  }
  const files = ["upstream/base/select.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/node_modules/@base-ui/react/select/popup/SelectPopup.mjs",
    "reference/node_modules/@base-ui/react/utils/popups/interactions/useListNavigation.mjs", "reference/select-authored-popup.html",
    "reference/select-authored-popup.tsx", "reference/capture-select-authored-popup.mjs"]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-authored-popup-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(reports.length, "official authored Select Popup profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
