import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/switch-authored-defaults"))
const port = 4391
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(repo, "artifacts/switch-authored-defaults-vite"),
  optimizeDeps: { entries: ["switch-authored-defaults.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
const controls = ["anchor", "submit", "reset", "custom"]
const captures = new Set(["anchor-enter", "custom-space", "readonly-submit", "disabled-anchor"])

async function capture(page, style, mode) {
  await page.goto(`http://127.0.0.1:${port}/switch-authored-defaults.html?style=${style}&mode=${mode}`)
  const editor = page.getByTestId("editor")
  await editor.waitFor()
  const configure = patch => page.evaluate(patch => window.configureSwitchDefaults(patch), patch)
  const click = id => page.getByTestId(id).click()
  const key = (id, key) => page.getByTestId(id).press(key)
  const phases = {
    initial: async () => {},
    "anchor-click": async () => click("anchor"),
    "anchor-enter": async () => key("anchor", "Enter"),
    "anchor-space": async () => key("anchor", "Space"),
    "anchor-cancel-default": async () => { await configure({ cancellation: "default" }); await click("anchor") },
    "anchor-cancel-component": async () => { await configure({ cancellation: "component" }); await key("anchor", "Enter") },
    "anchor-cancel-both": async () => { await configure({ cancellation: "both" }); await click("anchor") },
    "anchor-cancel-change": async () => { await configure({ cancellation: "proposal" }); await click("anchor") },
    "custom-enter": async () => { await configure({ cancellation: "none" }); await key("custom", "Enter") },
    "custom-space": async () => key("custom", "Space"),
    "submit-click": async () => click("submit"),
    "submit-implicit": async () => {
      await key("editor", "Enter")
      await editor.blur()
    },
    "submit-cancel-component": async () => { await configure({ cancellation: "component" }); await key("submit", "Space") },
    "reset-click": async () => { await configure({ cancellation: "none" }); await editor.fill("edited"); await click("reset") },
    "readonly-anchor-space": async () => { await configure({ readOnly: true }); await key("anchor", "Space") },
    "readonly-anchor-enter": async () => key("anchor", "Enter"),
    "readonly-submit": async () => key("submit", "Enter"),
    "readonly-implicit": async () => {
      await key("editor", "Enter")
      await editor.blur()
    },
    "readonly-cancel-default": async () => { await configure({ cancellation: "default" }); await click("submit") },
    "readonly-reset": async () => { await configure({ cancellation: "none" }); await key("reset", "Space") },
    "fieldset-anchor": async () => { await configure({ fieldset: true }); await key("anchor", "Enter") },
    "fieldset-implicit": async () => {
      await key("editor", "Enter")
      await editor.blur()
    },
    "disabled-anchor": async () => { await configure({ fieldset: false, disabled: true }); await key("anchor", "Enter") },
    "disabled-implicit": async () => {
      await key("editor", "Enter")
      await editor.blur()
    },
  }
  const states = []
  for (const [phase, step] of Object.entries(phases)) {
    await page.evaluate(() => {
      window.switchDefaultEvents.length = 0
      history.replaceState(null, "", location.pathname + location.search)
    })
    await step()
    await page.mouse.move(218, 96)
    const state = await page.evaluate(async ids => {
      document.body.getBoundingClientRect()
      await Promise.all(document.getAnimations().map(animation => animation.finished.catch(() => {})))
      const get = id => document.querySelector(`[data-testid="${id}"]`)
      const box = node => {
        const { x, y, width, height } = node.getBoundingClientRect()
        return [x, y, width, height]
      }
      return {
        events: [...window.switchDefaultEvents],
        destination: location.hash || null,
        entries: [...new FormData(get("form")).entries()],
        controls: Object.fromEntries(ids.map(id => {
          const root = get(id)
          return [id, { checked: root.getAttribute("aria-checked") === "true",
            box: box(root), thumb: box(root.querySelector('[data-slot="switch-thumb"]')) }]
        })),
      }
    }, controls)
    states.push({ phase, ...state })
    if (captures.has(phase)) {
      await page.screenshot({ path: path.join(output, `browser-${style}-${mode}-${phase}.png`) })
    }
  }
  for (const [phase, events, destination] of [
    ["anchor-click", ["anchor:click", "anchor:true"], null],
    ["anchor-enter", ["anchor:click", "anchor:false"], null],
    ["anchor-space", ["anchor:true"], null],
    ["anchor-cancel-default", ["anchor:click", "anchor:false"], null],
    ["anchor-cancel-component", ["anchor:click"], "#destination"],
    ["anchor-cancel-both", ["anchor:click"], null],
    ["anchor-cancel-change", ["anchor:click", "anchor:true"], null],
    ["custom-enter", ["custom:true"], null],
    ["custom-space", ["custom:false"], null],
    ["fieldset-implicit", [], null],
    ["disabled-implicit", [], null],
  ]) {
    const actual = states.find(state => state.phase === phase)
    assert.deepEqual([actual.events, actual.destination], [events, destination], phase)
  }
  return { style, mode, states }
}

let browser
try {
  await server.listen()
  await fs.mkdir(output, { recursive: true })
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe" })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 230, height: 110 }, deviceScaleFactor: 1 })
    reports.push(await capture(page, style, mode))
    await page.close()
  }
  const inputs = ["reference/switch-authored-defaults.html", "reference/switch-authored-defaults.tsx",
    "reference/capture-switch-authored-defaults.mjs", "reference/generate.mjs", "reference/document-theme.ts",
    "reference/package-lock.json", "upstream/base/switch.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css"]
  const sources = Object.fromEntries(await Promise.all(inputs.map(async name => [
    name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex"),
  ])))
  const { commit } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const report = { commit, browser: browser.version(), sources, reports }
  await fs.writeFile(path.join(output, "browser.json"), JSON.stringify(report, null, 2) + "\n")
  console.log(`Switch authored defaults: ${reports.length} windows, ${reports.reduce((n, r) => n + r.states.length, 0)} states`)
} finally {
  await browser?.close()
  await server.close()
}
