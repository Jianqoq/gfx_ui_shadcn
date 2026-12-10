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
const long = process.argv.includes("--long")
const viewport = long ? { width: 760, height: 900 } : { width: 520, height: 320 }
const port = 4274
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-native-select-placement"),
  optimizeDeps: { entries: ["native-select-placement.html"] }, server: { port, strictPort: true } })

async function observe(browser, style, mode, sample, direction = "ltr", horizontal = "natural") {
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
    const top = sample === "bottom" ? 260 : 24
    const anchor = await select.evaluate(async (control, { sample, top, viewport, direction, horizontal }) => {
      await document.fonts.ready
      Object.assign(control.closest("main").style, { width: `${viewport.width}px`, height: `${viewport.height}px` })
      Object.assign(control.parentElement.style, {
        position: "absolute", left: horizontal === "left" ? "8px" : "24px", top: `${top}px`,
        width: horizontal === "wide" ? "204px" : "",
      })
      if (typeof sample === "number") {
        control.dir = direction
        control.style.fontSize = `${sample}px`
        for (let index = 3; index < 40; index++) {
          const option = control.options[0].cloneNode(false)
          option.removeAttribute("data-testid")
          option.removeAttribute("selected")
          option.textContent = `Option ${String(index + 1).padStart(2, "0")}`
          option.value = String(index)
          control.add(option)
        }
      }
      const { x, y, width, height } = control.getBoundingClientRect()
      return { x, y, width, height, workArea: [screenX, screenY, screen.availWidth, screen.availHeight] }
    }, { sample, top, viewport, direction, horizontal })
    assert.deepEqual(anchor.workArea, [0, 0, viewport.width, viewport.height])
    assert.equal(anchor.y, top)
    await select.focus()
    const phases = []
    for (const [phase, key, open, value, caption] of [
      ["open", "Alt+ArrowDown", true, "a", "Apple"],
      long ? ["end", "End", true, "a", "Option 40"] : ["preview", "ArrowDown", true, "a", "Banana"],
      long ? ["accepted", "Enter", false, "39", "Option 40"] : ["accepted", "Enter", false, "b", "Banana"],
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
      if (phase === "open" || phase === "end") {
        const flow = direction === "rtl" ? "-rtl" : ""
        const position = horizontal !== "natural" ? `-${horizontal}` : ""
        const name = long
          ? `long-${style}-${mode}-${sample}${flow}${position}-${phase}`
          : `placement-${style}-${mode}-${sample}`
        await page.screenshot({ path: path.join(output, `browser-native-select-${name}.png`) })
      }
    }
    return { style, mode, ...(long ? { font: sample, direction, horizontal } : { edge: sample }), anchor, phases }
  } finally {
    await page.close()
  }
}

let browser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true,
    args: [`--screen-info={0,0 ${viewport.width}x${viewport.height}}`, "--window-position=0,0",
      `--window-size=${viewport.width},${viewport.height}`] })
  const reports = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      if (long) {
        for (const direction of ["ltr", "rtl"]) {
          reports.push(await observe(browser, style, mode, 14, direction))
        }
      } else {
        for (const edge of ["top", "bottom"]) {
          reports.push(await observe(browser, style, mode, edge))
        }
      }
    }
  }
  if (long) {
    for (const direction of ["ltr", "rtl"]) {
      reports.push(await observe(browser, "nova", "light", 20, direction))
    }
    for (const horizontal of ["left", "wide"]) {
      reports.push(await observe(browser, "vega", "dark", 14, "rtl", horizontal))
    }
  }
  const sources = Object.fromEntries(await Promise.all([
    "reference/capture-native-select-placement.mjs", "reference/native-selects.tsx",
    "reference/native-select-placement.html", "reference/native-select-placement.tsx", "reference/document-theme.ts",
    "reference/generated/reference.css", "reference/package-lock.json", "assets/Inter.ttf",
    "upstream/base/native-select.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "tests/fixtures/native-select-cases.json",
  ].map(async name => [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  const suite = long ? "long" : "placement"
  await fs.writeFile(path.join(output, `browser-native-select-${suite}.json`),
    JSON.stringify({ chromium: browser.version(), viewport, sources, reports }, null, 2) + "\n")
  console.log(`Captured ${reports.length} browser ${suite} profiles`)
} finally {
  await browser?.close()
  await server.close()
}
