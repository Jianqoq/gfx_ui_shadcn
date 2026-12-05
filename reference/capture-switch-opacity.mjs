import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/switch-opacity"))
const port = 4393
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(repo, "artifacts/switch-opacity-vite"),
  optimizeDeps: { entries: ["switch-opacity.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
const phases = [
  "initial", "focused", "disabled", "enabled", "disabled-unfocused",
  "sibling-label", "wrapped-label", "wrapped-switch", "disabled-labels",
]
const paintPhases = new Set(phases.slice(0, 5))

async function capture(page, style, mode) {
  await page.goto(`http://127.0.0.1:${port}/switch-opacity.html?style=${style}&mode=${mode}`)
  await page.getByRole("switch", { name: "Sibling label" }).waitFor()
  await page.getByRole("switch", { name: "Wrapped label" }).waitFor()
  const subject = page.getByTestId("switch")
  const owner = await subject.elementHandle()
  const states = []
  for (const phase of phases) {
    if (phase === "focused") await page.keyboard.press("Tab")
    if (phase === "disabled") await page.evaluate(() => window.disablePaintedSwitch(true))
    if (phase === "enabled") await page.evaluate(() => window.disablePaintedSwitch(false))
    if (phase === "disabled-unfocused") {
      await subject.blur()
      await page.evaluate(() => window.disablePaintedSwitch(true))
    }
    if (phase === "sibling-label") await page.getByText("Sibling label").click()
    if (phase === "wrapped-label") await page.getByText("Wrapped label").click()
    if (phase === "wrapped-switch") await page.getByTestId("wrapped-switch").click()
    if (phase === "disabled-labels") {
      await page.evaluate(() => window.disableLabelledSwitches())
      await page.mouse.click(30, 77)
      await page.mouse.click(30, 104)
    }
    const state = await page.evaluate(async () => {
      document.body.getBoundingClientRect()
      await Promise.all(document.getAnimations().map(animation => animation.finished.catch(() => {})))
      const get = id => document.querySelector(`[data-testid="${id}"]`)
      const box = node => {
        const { x, y, width, height } = node.getBoundingClientRect()
        return [x, y, width, height]
      }
      const root = get("switch")
      return {
        focused: root === document.activeElement,
        disabled: root.getAttribute("aria-disabled") === "true",
        opacity: Number(getComputedStyle(root).opacity),
        labelled: Object.fromEntries(["sibling", "wrapped"].map(key => {
          const node = get(key + "-switch")
          return [key, { checked: node.getAttribute("aria-checked") === "true", disabled: node.disabled,
            label: node.labels[0]?.dataset.testid }]
        })),
        boxes: {
          switch: box(root), red: box(get("red")), blue: box(get("blue")), sibling: box(get("sibling")),
          thumb: box(root.querySelector('[data-slot="switch-thumb"]')),
        },
      }
    })
    assert.equal(state.focused, ["focused", "disabled", "enabled"].includes(phase))
    assert.equal(state.opacity, state.disabled ? 0.5 : 1)
    assert.ok(await owner.evaluate(el => el.isConnected))
    if (paintPhases.has(phase)) {
      await page.screenshot({ path: path.join(output, `browser-${style}-${mode}-${phase}.png`) })
    }
    states.push({ phase, ...state })
  }
  assert.deepEqual(states.slice(5).map(state => [state.labelled.sibling.checked, state.labelled.wrapped.checked]), [
    [true, false], [true, true], [true, false], [true, false],
  ])
  assert.ok(states.every(state => state.labelled.sibling.label === "sibling-label"
    && state.labelled.wrapped.label === "wrapped-label"))
  return { style, mode, states }
}

let browser
try {
  await server.listen()
  await fs.mkdir(output, { recursive: true })
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe" })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 150, height: 124 }, deviceScaleFactor: 1 })
    reports.push(await capture(page, style, mode))
    await page.close()
  }
  const inputs = ["reference/switch-opacity.html", "reference/switch-opacity.tsx",
    "reference/capture-switch-opacity.mjs", "reference/generate.mjs", "reference/document-theme.ts",
    "reference/package-lock.json", "upstream/base/switch.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css", "upstream/base/label.tsx"]
  const sources = Object.fromEntries(await Promise.all(inputs.map(async name => [
    name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex"),
  ])))
  const { commit } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const report = { commit, browser: browser.version(), sources, reports }
  await fs.writeFile(path.join(output, "browser.json"), JSON.stringify(report, null, 2) + "\n")
  console.log(`Switch root opacity: ${reports.length} windows, ${reports.reduce((n, r) => n + r.states.length, 0)} states`)
} finally {
  await browser?.close()
  await server.close()
}
