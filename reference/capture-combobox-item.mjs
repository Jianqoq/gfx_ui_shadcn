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
  optimizeDeps: { entries: ["combobox-item.html"], include: ["@base-ui/react"] },
  server: { host: "127.0.0.1", port: 4359, strictPort: true, watch: null, ws: false },
})

async function settle(page) {
  await page.evaluate(async () => {
    await document.fonts.ready
    const popup = document.querySelector('[data-testid="popup"]')
    for (const animation of popup?.getAnimations() ?? []) animation.finish()
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
  })
}

async function read(page) {
  return page.evaluate(() => {
    const find = name => document.querySelector(`[data-testid="${name}"]`)
    const input = find("input")
    const option = find("apple")
    const item = option?.getClientRects().length ? option : null
    const mark = item && find("mark")
    const bounds = box => [box.x, box.y, box.width, box.height]
    let geometry = null
    if (item && mark) {
      const row = item.getBoundingClientRect()
      const child = mark.getBoundingClientRect()
      geometry = {
        row: bounds(row),
        mark: [child.x - row.x, child.y - row.y, child.width, child.height],
      }
    }
    return {
      open: input.getAttribute("aria-expanded") === "true",
      focused: document.activeElement === input,
      value: input.value,
      calls: Number(find("calls").textContent),
      active: !!item && input.getAttribute("aria-activedescendant") === item.id,
      role: item?.getAttribute("role") ?? null,
      tag: item?.tagName ?? null,
      state: item ? JSON.parse(item.dataset.renderState) : null,
      geometry,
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
  for (const [style, mode, method] of ["nova", "vega"].flatMap(style =>
    ["light", "dark"].flatMap(mode => ["pointer", "keyboard"].map(method => [style, mode, method]))
  )) {
    const page = await browser.newPage({ viewport: { width: 620, height: 360 }, deviceScaleFactor: 1 })
    const errors = []
    page.on("pageerror", error => errors.push(error.stack ?? error.message))
    const url = new URL("http://127.0.0.1:4359/combobox-item.html")
    url.search = new URLSearchParams({ style, mode })
    await page.goto(url.toString(), { waitUntil: "networkidle" })
    await page.getByTestId("input").click({ timeout: 6000 }).catch(error => {
      throw new Error(`Could not open ${style}/${mode}: ${errors.join("\n") || error.message}`)
    })
    await page.getByTestId("apple").waitFor()
    await settle(page)
    const opened = await read(page)
    const item = await page.getByTestId("apple").elementHandle()
    assert.equal(opened.tag, "SECTION")
    assert.equal(opened.role, "option")
    assert.equal(opened.focused, true)
    const input = page.getByTestId("input")
    const option = page.getByTestId("apple")
    const activate = () => method === "keyboard" ? input.press("Enter") : option.click()
    if (method === "keyboard") await input.press("ArrowDown")
    else await option.hover()
    await page.waitForFunction(() => {
      const option = document.querySelector('[data-testid="apple"]')
      return JSON.parse(option.dataset.renderState).highlighted
    })
    const highlighted = await read(page)
    assert.equal(highlighted.active, true)
    await activate()
    await page.waitForFunction(() => document.querySelector('[data-testid="calls"]').textContent === "1")
    const vetoed = await read(page)
    assert.equal(vetoed.value, "")
    assert.equal(vetoed.open, true)
    assert.equal(vetoed.focused, true)
    assert(await item.evaluate(node => node === document.querySelector('[data-testid="apple"]')))
    await activate()
    await page.waitForFunction(() => {
      const input = document.querySelector('[data-testid="input"]')
      return input.value === "Apple" && input.getAttribute("aria-expanded") === "false"
    })
    await settle(page)
    await page.getByTestId("apple").waitFor({ state: "hidden" })
    const committed = await read(page)
    assert.equal(committed.focused, true)
    assert.equal(committed.calls, 2)
    assert.deepEqual(errors, [])
    reports.push({ style, mode, method, opened, highlighted, vetoed, committed })
    await page.close()
  }
  const files = ["upstream/base/combobox.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/node_modules/@base-ui/react/combobox/item/ComboboxItem.mjs",
    "reference/node_modules/@base-ui/react/combobox/input/ComboboxInput.mjs", "reference/combobox-item.html",
    "reference/combobox-item.tsx", "reference/capture-combobox-item.mjs", "reference/document-theme.ts"]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/combobox-item-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(reports.length, "official authored Combobox option profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
