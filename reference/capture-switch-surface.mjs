import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const artifacts = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/switch-surface"))
const port = 4381
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(repo, "artifacts/switch-surface-vite"),
  optimizeDeps: { entries: ["switch-surface.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})

async function capture(page, style, mode, scale) {
  const errors = []
  page.on("pageerror", error => errors.push(error.message))
  await page.goto(`http://127.0.0.1:${port}/switch-surface.html?style=${style}&mode=${mode}`)
  await page.getByRole("switch", { name: "Alerts", exact: true }).waitFor()
  const surface = await page.evaluate(() => {
    const cases = { alerts: [112, 40], small: [190, 145], disabled: [112, 88], "read-only": [190, 88] }
    return Object.fromEntries(Object.entries(cases).map(([id, [x, y]]) => {
      const root = document.querySelector(`[data-testid="${id}"]`)
      const thumb = root.querySelector("[data-slot=switch-thumb]")
      const box = root.getBoundingClientRect()
      const { width, height } = box
      const hit = (px, py) => document.elementFromPoint(px, py)?.closest("[data-slot=switch]") === root
      const trackStyle = getComputedStyle(root)
      const thumbStyle = getComputedStyle(thumb)
      return [id, {
        bounds: [box.x, box.y, width, height], cursor: trackStyle.cursor, shadow: trackStyle.boxShadow,
        track: [trackStyle.transitionProperty, trackStyle.transitionDuration, trackStyle.transitionTimingFunction],
        thumb: [thumbStyle.transitionProperty, thumbStyle.transitionDuration, thumbStyle.transitionTimingFunction],
        xHits: Array.from({ length: 15 }, (_, i) => [hit(x - i, y + 5), hit(x + width + i, y + 5)]),
        yHits: Array.from({ length: 11 }, (_, i) => [hit(x + 5, y - i), hit(x + 5, y + Math.ceil(height) + i)]),
      }]
    }))
  })
  assert.equal(surface.disabled.cursor, "not-allowed")
  assert.equal(surface.alerts.track[1], "0.15s")
  assert.equal(surface.alerts.thumb[1], "0.15s")
  assert.match(surface.alerts.thumb[0], /translate/)
  const states = []
  async function state(phase, screenshot = false) {
    await page.evaluate(async () => {
      await document.fonts.ready
      document.body.getBoundingClientRect()
      await Promise.all(document.getAnimations().map(animation => animation.finished.catch(() => {})))
    })
    const data = await page.evaluate(() => {
      const node = id => document.querySelector(`[data-testid="${id}"]`)
      const owner = document.querySelector("#owner")
      const input = owner.querySelector("input[type=checkbox][name=alerts]")
      return {
        checked: node("alerts").getAttribute("aria-checked") === "true",
        inputChecked: input.checked, valid: input.validity.valid, entries: [...new FormData(owner)],
        changes: Number(node("changes").textContent),
        disabledChecked: node("disabled").getAttribute("aria-checked") === "true",
        readOnlyChecked: node("read-only").getAttribute("aria-checked") === "true",
        smallChecked: node("small").getAttribute("aria-checked") === "true",
        focused: document.activeElement === node("alerts"),
        focusVisible: node("alerts").matches(":focus-visible"),
      }
    })
    if (screenshot && scale === 1) {
      await page.screenshot({ path: path.join(artifacts, `browser-${style}-${mode}-${phase}.png`) })
    }
    if (process.env.SHADCN_SWITCH_SCALES && (phase === "initial" || phase === "expanded")) {
      await page.screenshot({ path: path.join(artifacts, `browser-${style}-${mode}-${phase}-${scale}.png`) })
    }
    states.push({ phase, ...data })
  }
  await state("initial", true)
  await page.mouse.click(99, 49)
  await state("miss")
  await page.mouse.click(102, 49)
  await state("expanded", true)
  await page.getByTestId("reset").click()
  await state("reset")
  await page.getByTestId("before").click()
  await page.keyboard.press("Tab")
  await state("focus", true)
  await page.keyboard.press("Space")
  await state("space")
  await page.keyboard.press("Enter")
  await state("enter", true)
  await page.mouse.click(102, 95)
  await page.getByTestId("read-only").click()
  await state("inert")
  await page.mouse.click(180, 152)
  await state("small", true)
  assert.deepEqual(states.map(s => [s.checked, s.inputChecked, s.changes, s.focusVisible]), [
    [false, false, 0, false], [false, false, 0, false], [true, true, 1, false], [true, false, 1, false],
    [true, false, 1, true], [true, true, 1, true], [false, false, 2, true],
    [false, false, 2, false], [false, false, 2, false],
  ])
  assert.ok(states.every(state => state.disabledChecked && state.readOnlyChecked))
  assert.ok(states.at(-1).smallChecked)
  assert.deepEqual(errors, [])
  return { style, mode, surface, states }
}

let browser
try {
  await server.listen()
  await fs.mkdir(artifacts, { recursive: true })
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe" })
  const reports = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const scales = process.env.SHADCN_SWITCH_SCALES ? [1, 1.25, 1.5, 2] : [1]
      for (const scale of scales) {
        const page = await browser.newPage({ viewport: { width: 288, height: 190 }, deviceScaleFactor: scale })
        const report = await capture(page, style, mode, scale)
        if (scale === 1) reports.push(report)
        await page.close()
      }
    }
  }
  const inputs = ["reference/switch-surface.html", "reference/switch-surface.tsx",
    "reference/capture-switch-surface.mjs", "reference/generate.mjs", "reference/package-lock.json",
    "upstream/base/switch.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css", "upstream/themes.ts"]
  const sources = Object.fromEntries(await Promise.all(inputs.map(async name => [
    name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex"),
  ])))
  const { commit } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const report = { commit, browser: browser.version(), sources, reports }
  await fs.writeFile(path.join(artifacts, "browser.json"), JSON.stringify(report, null, 2) + "\n")
  console.log(`Switch browser surface: ${reports.length} windows, ${reports.reduce((n, row) => n + row.states.length, 0)} states`)
} finally {
  await browser?.close()
  await server.close()
}
