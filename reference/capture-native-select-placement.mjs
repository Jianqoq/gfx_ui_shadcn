import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.dirname(root)
const output = path.join(repo, "artifacts")
const viewport = { width: 520, height: 320 }
const port = 4274
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-native-select-placement"),
  optimizeDeps: { entries: ["native-select-placement.html"] }, server: { port, strictPort: true } })

async function observe(browser, style, mode, edge) {
  const page = await browser.newPage({ viewport })
  try {
    // Set the actual Headless work area and window origin. Page-level screen emulation
    // changes DOM readings but leaves the native popup's work area unchanged.
    const cdp = await page.context().newCDPSession(page)
    const { windowId } = await cdp.send("Browser.getWindowForTarget")
    await cdp.send("Browser.setWindowBounds", { windowId, bounds: { left: 0, top: 0, ...viewport } })
    await page.goto(`http://127.0.0.1:${port}/native-select-placement.html?style=${style}&mode=${mode}&case=single-default`)
    const select = page.locator("select")
    await select.waitFor()
    const top = edge === "bottom" ? 260 : 24
    const anchor = await select.evaluate(async (control, top) => {
      await document.fonts.ready
      Object.assign(control.closest("main").style, { width: "520px", height: "320px" })
      Object.assign(control.parentElement.style, { position: "absolute", left: "24px", top: `${top}px` })
      const { x, y, width, height } = control.getBoundingClientRect()
      return { x, y, width, height, workArea: [screenX, screenY, screen.availWidth, screen.availHeight] }
    }, top)
    assert.deepEqual(anchor.workArea, [0, 0, 520, 320])
    assert.equal(anchor.y, top)
    await select.focus()
    const phases = []
    for (const [phase, key, open, value, caption] of [
      ["open", "Alt+ArrowDown", true, "a", "Apple"],
      ["preview", "ArrowDown", true, "a", "Banana"],
      ["accepted", "Enter", false, "b", "Banana"],
    ]) {
      await page.keyboard.press(key)
      await page.waitForFunction(open => document.querySelector("select").matches(":open") === open, open)
      const state = await select.evaluate(control => ({ value: control.value,
        open: control.matches(":open"), focused: document.activeElement === control,
        events: JSON.parse(document.querySelector('[data-testid="events"]').textContent) }))
      const tree = await cdp.send("Accessibility.getFullAXTree")
      state.caption = tree.nodes.find(node => !node.ignored && node.role?.value === "combobox")?.value?.value
      assert.deepEqual([state.value, state.open, state.focused, state.caption], [value, open, true, caption])
      assert.deepEqual(state.events.map(event => event.kind), phase === "accepted" ? ["input", "change"] : [])
      phases.push({ phase, ...state })
      if (phase === "open") {
        await page.screenshot({ path: path.join(output, `browser-native-select-placement-${style}-${mode}-${edge}.png`) })
      }
    }
    return { style, mode, edge, anchor, phases }
  } finally {
    await page.close()
  }
}

let browser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true,
    args: ["--screen-info={0,0 520x320}", "--window-position=0,0", "--window-size=520,320"] })
  const reports = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      for (const edge of ["top", "bottom"]) {
        reports.push(await observe(browser, style, mode, edge))
      }
    }
  }
  const sources = Object.fromEntries(await Promise.all([
    "reference/capture-native-select-placement.mjs", "reference/native-selects.tsx",
    "reference/native-select-placement.html", "reference/native-select-placement.tsx", "reference/document-theme.ts",
    "reference/generated/reference.css", "reference/package-lock.json", "assets/Inter.ttf",
    "upstream/base/native-select.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "tests/fixtures/native-select-cases.json",
  ].map(async name => [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  await fs.writeFile(path.join(output, "browser-native-select-placement.json"),
    JSON.stringify({ chromium: browser.version(), viewport, sources, reports }, null, 2) + "\n")
  console.log(`Captured ${reports.length} browser work-area profiles`)
} finally {
  await browser?.close()
  await server.close()
}
