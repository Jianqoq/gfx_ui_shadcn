import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/switch-render-root"))
const port = 4387
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(repo, "artifacts/switch-render-root-vite"),
  optimizeDeps: { entries: ["switch-render-root.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
const controls = ["native", "custom"]

async function capture(page, style, mode) {
  await page.goto(`http://127.0.0.1:${port}/switch-render-root.html?style=${style}&mode=${mode}`)
  await page.getByRole("switch", { name: "native" }).waitFor()
  const owners = await Promise.all(controls.map(id => page.getByTestId(id).elementHandle()))
  const focus = id => page.getByTestId(id).focus()
  const configure = patch => page.evaluate(patch => window.configureSwitchRoots(patch), patch)
  const phases = {
    initial: async () => {},
    "native-enter": async () => { await focus("before"); await page.keyboard.press("Tab"); await page.keyboard.press("Enter") },
    "custom-enter": async () => { await page.keyboard.press("Tab"); await page.keyboard.press("Enter") },
    "custom-space": async () => page.keyboard.press("Space"),
    "child-click": async () => { await focus("before"); await page.getByTestId("custom-target").click() },
    "padding-click": async () => { await focus("before"); await page.mouse.click(102, 53) },
    "cancel-native": async () => { await configure({ cancel: true }); await focus("native"); await page.keyboard.press("Enter") },
    "cancel-custom": async () => { await focus("before"); await page.getByTestId("custom-target").click() },
    "read-only": async () => { await configure({ cancel: false, readOnly: true }); await focus("native"); await page.keyboard.press("Enter") },
    "disabled-native": async () => { await focus("before"); await configure({ readOnly: false, disabled: true }); await focus("native") },
    "disabled-custom": async () => { await focus("custom"); await page.keyboard.press("Space") },
    "disabled-fieldset": async () => { await focus("before"); await configure({ disabled: false, fieldset: true }); await focus("native") },
    "fieldset-custom": async () => { await focus("custom"); await page.keyboard.press("Enter") },
    "fieldset-cleared": async () => { await focus("before"); await configure({ fieldset: false }); await page.keyboard.press("Tab") },
  }
  const states = []
  for (const [phase, step] of Object.entries(phases)) {
    await step()
    await page.mouse.move(218, 105)
    const state = await page.evaluate(async ids => {
      await document.fonts.ready
      document.body.getBoundingClientRect()
      await Promise.all(document.getAnimations().map(animation => animation.finished.catch(() => {})))
      const get = id => document.querySelector(`[data-testid="${id}"]`)
      const box = node => {
        const { x, y, width, height } = node.getBoundingClientRect()
        return [x, y, width, height]
      }
      return {
        focus: document.activeElement.dataset.testid ?? null,
        focusVisible: document.activeElement.matches(":focus-visible"),
        events: [...window.switchRootEvents],
        entries: [...new FormData(get("form")).entries()],
        controls: Object.fromEntries(ids.map(id => {
          const root = get(id)
          return [id, { tag: root.localName, slot: root.dataset.slot, authored: root.dataset.authored,
            type: root.getAttribute("type"), tab: root.tabIndex, checked: root.getAttribute("aria-checked") === "true",
            disabled: root.matches(":disabled") || root.getAttribute("aria-disabled") === "true",
            readOnly: root.getAttribute("aria-readonly") === "true", required: root.getAttribute("aria-required") === "true",
            box: box(root), thumb: box(root.querySelector('[data-slot="switch-thumb"]')) }]
        })),
      }
    }, controls)
    for (const [index, id] of controls.entries()) {
      assert.ok(await owners[index].evaluate((node, key) => node.dataset.testid === key && node.isConnected, id))
      assert.equal(state.controls[id].slot, "switch")
      assert.equal(state.controls[id].authored, id)
    }
    if (["initial", "native-enter", "child-click", "disabled-custom"].includes(phase)) {
      await page.screenshot({ path: path.join(output, `browser-${style}-${mode}-${phase}.png`) })
    }
    states.push({ phase, ...state })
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
  const inputs = ["reference/switch-render-root.html", "reference/switch-render-root.tsx",
    "reference/capture-switch-render-root.mjs", "reference/generate.mjs", "reference/document-theme.ts",
    "reference/package-lock.json", "upstream/base/switch.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css"]
  const sources = Object.fromEntries(await Promise.all(inputs.map(async name => [
    name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex"),
  ])))
  const { commit } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const report = { commit, browser: browser.version(), sources, reports }
  await fs.writeFile(path.join(output, "browser.json"), JSON.stringify(report, null, 2) + "\n")
  console.log(`Switch authored root reference: ${reports.length} windows, ${reports.reduce((n, r) => n + r.states.length, 0)} states`)
} finally {
  await browser?.close()
  await server.close()
}
