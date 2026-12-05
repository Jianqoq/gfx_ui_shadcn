import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/switch-direction"))
const port = 4385

// Exact additions produced on the installed Nova and Vega Switch class strings by
// the pinned shadcn applyRtlMapping (Git blob cf2548ec65554a8c89fc6d740cca5b58f6cc3d0f).
for (const style of ["nova", "vega"]) {
  const filename = path.join(root, "generated", style, "switch")
  const source = await fs.readFile(filename + ".tsx", "utf8")
  const pattern = /(group-data-\[size=(?:default|sm)\]\/switch:data-(?:checked|unchecked):)translate-x-(\S+)/g
  assert.equal([...source.matchAll(pattern)].length, 4)
  await fs.writeFile(filename + "-rtl.tsx", source.replace(pattern, (original, selector, length) =>
    `${original} rtl:${selector}-translate-x-${length}`))
}
await fs.writeFile(path.join(root, "generated/components/switch-rtl.tsx"), `
import * as nova from "../nova/switch-rtl"
import * as vega from "../vega/switch-rtl"
export const Switch = new URLSearchParams(location.search).get("style") === "vega" ? vega.Switch : nova.Switch
`)

const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(repo, "artifacts/switch-direction-vite"),
  optimizeDeps: { entries: ["switch-direction.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})

const phases = ["initial", "checked", "context-only", "layout-rtl", "rtl-space", "rtl-padded", "reset"]
const controls = ["primary", "small", "disabled"]

async function capture(page, style, mode) {
  await page.goto(`http://127.0.0.1:${port}/switch-direction.html?style=${style}&mode=${mode}`)
  await page.getByRole("switch", { name: "Alerts" }).waitFor()
  const owners = await Promise.all(controls.map(id => page.getByTestId(id).elementHandle()))
  const states = []
  let midpoint
  for (const phase of phases) {
    if (phase === "checked") {
      await page.getByTestId("before").click()
      await page.keyboard.press("Tab")
      await page.keyboard.press("Space")
    }
    if (phase === "context-only") {
      await page.evaluate(() => window.setSwitchScopes({ context: "rtl" }))
    }
    if (phase === "layout-rtl") {
      midpoint = await page.evaluate(ids => {
        window.setSwitchScopes({ inline: "rtl" })
        const result = {}
        const properties = ids.map(id => {
          const root = document.querySelector(`[data-testid="${id}"]`)
          const thumb = root.querySelector('[data-slot="switch-thumb"]')
          const readX = () => thumb.getBoundingClientRect().x - root.getBoundingClientRect().x
          readX()
          const transition = thumb.getAnimations().find(a => a.transitionProperty === "translate")
          if (!transition) throw new Error(`No direction transition for ${id}`)
          transition.pause()
          return { id, readX, transition, easing: getComputedStyle(thumb).transitionTimingFunction }
        })
        for (const { id, readX, transition, easing } of properties) {
          const samples = {}
          for (const time of [0, 75, 150]) {
            transition.currentTime = time
            samples[time] = readX()
          }
          result[id] = {
            samples, duration: transition.effect.getTiming().duration,
            easing,
          }
          transition.finish()
        }
        return result
      }, controls)
    }
    if (phase === "rtl-space") await page.keyboard.press("Space")
    if (phase === "rtl-padded") {
      await page.getByTestId("before").click()
      await page.mouse.click(158, 45)
    }
    if (phase === "reset") {
      await page.evaluate(() => window.setSwitchScopes({ inline: "ltr", context: "ltr" }))
    }
    await page.mouse.move(241, 121)
    const scene = await page.evaluate(async ids => {
      await document.fonts.ready
      document.body.getBoundingClientRect()
      await Promise.all(document.getAnimations().map(animation => animation.finished.catch(() => {})))
      const byId = id => document.querySelector(`[data-testid="${id}"]`)
      const bounds = node => {
        const { x, y, width, height } = node.getBoundingClientRect()
        return [x, y, width, height]
      }
      return {
        focus: document.activeElement.dataset.testid ?? null,
        focusVisible: document.activeElement.matches(":focus-visible"),
        changes: Number(byId("changes").textContent),
        controls: Object.fromEntries(ids.map(id => {
          const root = byId(id)
          const thumb = root.querySelector('[data-slot="switch-thumb"]')
          const trackBox = bounds(root)
          const thumbBox = bounds(thumb)
          return [id, { trackBox, thumbBox, checked: root.getAttribute("aria-checked") === "true",
            inline: getComputedStyle(root).direction }]
        })),
      }
    }, controls)
    for (const [index, id] of controls.entries()) {
      assert.ok(await owners[index].evaluate((node, key) =>
        node === document.querySelector(`[data-testid="${key}"]`), id))
    }
    await page.screenshot({ path: path.join(output, `browser-${style}-${mode}-${phase}.png`) })
    states.push({ phase, ...scene })
  }
  assert.deepEqual(states.map(s => [s.focus, s.focusVisible, s.changes]), [
    [null, false, 0], ["primary", true, 1], ["primary", true, 1], ["primary", true, 1],
    ["primary", true, 2], ["primary", false, 3], ["primary", false, 3],
  ])
  const relative = control => control.thumbBox[0] - control.trackBox[0]
  assert.deepEqual(states.map(s => controls.map(id => relative(s.controls[id]))), [
    [1, 11, 11], [15, 11, 11], [15, 11, 11], [1, -9, 1],
    [15, -9, 1], [1, -9, 1], [15, 11, 11],
  ])
  assert.deepEqual(states.map(s => s.controls.primary.inline), ["ltr", "ltr", "ltr", "rtl", "rtl", "rtl", "ltr"])
  assert.ok(states.every(s => s.controls.small.inline === "ltr"))
  for (const id of controls) {
    assert.equal(midpoint[id].duration, 150)
    assert.equal(midpoint[id].easing, "cubic-bezier(0.4, 0, 0.2, 1)")
  }
  return { style, mode, midpoint, states }
}

let browser
try {
  await server.listen()
  await fs.mkdir(output, { recursive: true })
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe" })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 260, height: 140 }, deviceScaleFactor: 1 })
    reports.push(await capture(page, style, mode))
    await page.close()
  }
  const inputs = ["reference/switch-direction.html", "reference/switch-direction.tsx",
    "reference/capture-switch-direction.mjs", "reference/generate.mjs", "reference/document-theme.ts",
    "reference/package-lock.json", "upstream/base/direction.tsx", "upstream/base/switch.tsx",
    "upstream/styles/nova.css", "upstream/styles/vega.css"]
  const sources = Object.fromEntries(await Promise.all(inputs.map(async name => [
    name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex"),
  ])))
  const { commit } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const report = {
    commit, rtlTransformerCommit: commit, rtlTransformerBlob: "cf2548ec65554a8c89fc6d740cca5b58f6cc3d0f",
    browser: browser.version(), sources, reports,
  }
  await fs.writeFile(path.join(output, "browser.json"), JSON.stringify(report, null, 2) + "\n")
  console.log(`Switch direction reference: ${reports.length} windows, ${reports.reduce((n, r) => n + r.states.length, 0)} states`)
} finally {
  await browser?.close()
  await server.close()
}
