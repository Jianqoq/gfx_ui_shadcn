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
  optimizeDeps: { entries: ["select-authored-scroll-arrow.html"] },
  server: { host: "127.0.0.1", port: 4341, strictPort: true, watch: null, ws: false },
})

async function reading(page) {
  return page.getByTestId("popup").evaluate(popup => {
    const list = popup.querySelector('[role="listbox"]')
    const box = popup.getBoundingClientRect()
    const arrow = name => {
      const node = popup.querySelector('[data-testid="' + name + '"]')
      if (!node) return null
      const b = node.getBoundingClientRect()
      return {
        top: b.top - box.top, bottom: box.bottom - b.bottom, height: b.height, width: b.width,
        tag: node.tagName, author: node.dataset.author, slot: node.dataset.slot,
        side: node.dataset.side, direction: node.dataset.direction, state: node.dataset.state,
        visible: node.hasAttribute("data-visible"), ariaHidden: node.getAttribute("aria-hidden"),
        child: node.firstElementChild.tagName,
      }
    }
    return { scroll: list.scrollTop, up: arrow("up"), down: arrow("down"), counts: { ...window.arrowCounts },
      highlighted: list.querySelector('[data-highlighted]')?.textContent ?? null,
      focused: document.activeElement?.closest('[role="option"]')?.textContent ?? null }
  })
}
async function hover(page, name) {
  const box = await page.getByTestId(name).boundingBox()
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2)
}
function policy(page, value) {
  return page.evaluate(value => Object.assign(window.arrowPolicy, value), value)
}
function eventState({ scroll, highlighted, focused, counts }) {
  return { scroll, highlighted, focused, counts }
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 620, height: 360 }, deviceScaleFactor: 1 })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    for (const aligned of [true, false]) {
      await page.clock.install()
      await page.clock.pauseAt(new Date(Date.now() + 60000))
      const url = new URL("http://127.0.0.1:4341/select-authored-scroll-arrow.html")
      url.search = new URLSearchParams({ style, mode, align: String(aligned) })
      await page.goto(url.toString(), { waitUntil: "networkidle" })
      await page.evaluate(() => document.fonts.ready)
      await page.mouse.move(594, 344)
      await page.getByTestId("trigger").focus()
      await page.keyboard.press("ArrowDown")
      await page.clock.runFor(192)
      await page.getByTestId("popup").evaluate(popup => {
        for (const animation of popup.getAnimations()) animation.finish()
      })
      const initial = await reading(page)
      assert.equal(initial.up.height, 28)
      assert.equal(initial.up.visible, false)
      assert.equal(initial.up.side, aligned ? "none" : "bottom")
      assert.equal(initial.up.ariaHidden, "true")
      const states = { initial, events: {} }
      assert.equal(initial.highlighted, "00")
      await policy(page, { move: true })
      await hover(page, aligned ? "down" : "up")
      await page.clock.runFor(100)
      states.events.movePrevented = eventState(await reading(page))
      assert.equal(states.events.movePrevented.scroll, initial.scroll)
      assert.equal(states.events.movePrevented.highlighted, initial.highlighted)
      assert(states.events.movePrevented.counts[aligned ? "down" : "up"] > 0)
      await page.mouse.move(594, 344)
      await policy(page, { move: false })
      await hover(page, "up")
      states.events.inactiveEntered = eventState(await reading(page))
      assert.equal(states.events.inactiveEntered.highlighted, null)
      assert.equal(states.events.inactiveEntered.focused, initial.focused)
      await page.clock.runFor(100)
      assert.equal((await reading(page)).scroll, initial.scroll)
      await page.mouse.move(594, 344)
      if (aligned) {
        assert.equal(initial.down.height, 42)
        assert.equal(initial.down.visible, true)
        await policy(page, { dom: true })
        await hover(page, "down")
        states.entered = await reading(page)
        assert(states.entered.counts.down > 0)
        await page.clock.runFor(39)
        assert.equal((await reading(page)).scroll, initial.scroll)
        await page.clock.runFor(1)
        states.first = await reading(page)
        assert(states.first.scroll > initial.scroll)
        await policy(page, { dom: false })
        const down = [states.first.scroll]
        for (let i = 0; i < 6; i++) {
          await page.clock.runFor(40)
          down.push((await reading(page)).scroll)
        }
        await page.mouse.move(594, 344)
        states.left = await reading(page)
        assert(states.left.counts.leaveDown > 0)
        await page.clock.runFor(160)
        assert.equal((await reading(page)).scroll, states.left.scroll)
        await hover(page, "up")
        const up = []
        for (let i = 0; i < 6; i++) {
          await page.clock.runFor(40)
          up.push((await reading(page)).scroll)
        }
        await page.mouse.move(594, 344)
        states.back = await reading(page)
        assert(states.back.scroll < states.left.scroll)
        assert(states.back.counts.up > 0 && states.back.counts.leaveUp > 0)
        states.trajectory = { down, up }

        await hover(page, "down")
        await page.clock.runFor(40)
        states.events.beforePreventedLeave = eventState(await reading(page))
        await policy(page, { leave: true })
        await page.mouse.move(594, 344)
        await page.clock.runFor(80)
        states.events.afterPreventedLeave = eventState(await reading(page))
        assert(states.events.afterPreventedLeave.scroll > states.events.beforePreventedLeave.scroll)
        assert(states.events.afterPreventedLeave.counts.leaveDown > states.events.beforePreventedLeave.counts.leaveDown)
        await policy(page, { leave: false })
        await hover(page, "down")
        await page.mouse.move(594, 344)
        states.events.afterDefaultLeave = eventState(await reading(page))
        await page.clock.runFor(160)
        assert.equal((await reading(page)).scroll, states.events.afterDefaultLeave.scroll)
      } else {
        assert.equal(initial.down, null)
      }
      assert.deepEqual(errors, [])
      reports.push({ style, mode, aligned, states })
    }
    await page.close()
  }

  const files = [
    "upstream/base/select.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/node_modules/@base-ui/react/select/scroll-arrow/SelectScrollArrow.mjs",
    "reference/node_modules/@base-ui/react/merge-props/mergeProps.mjs",
    "reference/select-authored-scroll-arrow.html", "reference/select-authored-scroll-arrow.tsx",
    "reference/capture-select-authored-scroll-arrow.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-authored-scroll-arrow-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(reports.length, "official authored Select scroll-arrow profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
