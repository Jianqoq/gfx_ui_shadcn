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
const port = 4293
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-native-select-direction"),
  optimizeDeps: { entries: ["native-select-placement.html"] },
  server: { port, strictPort: true },
})

async function capture(browser, style, mode, direction) {
  const page = await browser.newPage({ viewport, reducedMotion: "reduce" })
  try {
    await page.goto(`http://127.0.0.1:${port}/native-select-placement.html?style=${style}&mode=${mode}&case=rtl`)
    const select = page.locator("select")
    await select.evaluate(async (control, dir) => {
      await document.fonts.ready
      control.removeAttribute("dir")
      control.form.dir = dir
      Object.assign(control.parentElement.style, { position: "absolute", top: "24px", left: "24px", width: "204px" })
    }, direction)
    const phases = []
    async function record(phase) {
      const state = await select.evaluate(control => {
        const box = element => {
          const { x, y, width, height } = element.getBoundingClientRect()
          return { x, y, width, height }
        }
        return {
          owner: box(control),
          icon: box(control.parentElement.querySelector("svg")),
          value: control.value,
          open: control.matches(":open"),
          events: JSON.parse(document.querySelector('[data-testid="events"]').textContent),
        }
      })
      const frame = `artifacts/browser-native-select-direction-${style}-${mode}-${direction}-${phase}.png`
      await page.screenshot({ path: path.join(repo, frame) })
      const sha256 = createHash("sha256").update(await fs.readFile(path.join(repo, frame))).digest("hex")
      phases.push({ phase, ...state, frame, sha256 })
    }
    await record("closed")
    await select.focus()
    await page.keyboard.press("Alt+ArrowDown")
    await page.waitForFunction(() => document.querySelector("select").matches(":open"))
    await record("popup")
    await page.keyboard.press("ArrowDown")
    await page.keyboard.press("Enter")
    await page.waitForFunction(() => !document.querySelector("select").matches(":open"))
    await record("accepted")
    assert.deepEqual(phases.map(({ value, open }) => [value, open]), [["b", false], ["b", true], ["c", false]])
    assert.deepEqual(phases[2].events.map(event => event.kind), ["input", "change"])
    return { style, mode, direction, phases }
  } finally {
    await page.close()
  }
}

let browser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--screen-info={0,0 520x320}"] })
  const reports = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      for (const direction of ["ltr", "rtl"]) {
        reports.push(await capture(browser, style, mode, direction))
      }
    }
  }
  const files = [
    "reference/capture-native-select-direction.mjs", "reference/native-select-placement.html",
    "reference/native-select-placement.tsx", "reference/native-selects.tsx", "reference/document-theme.ts",
    "reference/generated/reference.css", "reference/package-lock.json", "assets/Inter.ttf",
    "upstream/base/native-select.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "tests/fixtures/native-select-cases.json",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(output, "browser-native-select-direction.json"),
    JSON.stringify({ chromium: browser.version(), viewport, sources, reports }, null, 2) + "\n")
  console.log(`Captured ${reports.length} Native Select direction profiles`)
} finally {
  await browser?.close()
  await server.close()
}
