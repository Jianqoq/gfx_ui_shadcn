import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/switch-field-label"))
const port = 4383
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(repo, "artifacts/switch-field-label-vite"),
  optimizeDeps: { entries: ["switch-field-label.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})

async function capture(page, style, mode) {
  await page.goto(`http://127.0.0.1:${port}/switch-field-label.html?style=${style}&mode=${mode}`)
  await page.getByRole("switch", { name: "Wrapped" }).waitFor()
  const states = []
  for (const phase of ["initial", "peer", "wrapped", "checked", "invalid", "bare", "outside", "pointer"]) {
    if (phase === "peer") {
      await page.getByTestId("before").click()
      await page.keyboard.press("Tab")
    }
    if (["wrapped", "invalid", "bare", "outside"].includes(phase)) await page.keyboard.press("Tab")
    if (phase === "checked") await page.keyboard.press("Space")
    if (phase === "pointer") await page.getByTestId("wrapped").click()
    await page.mouse.move(308, 180)
    const result = await page.evaluate(async () => {
      await document.fonts.ready
      document.body.getBoundingClientRect()
      await Promise.all(document.getAnimations().map(animation => animation.finished.catch(() => {})))
      const read = id => document.querySelector(`[data-testid="${id}"]`)
      const paint = id => {
        const node = read(id)
        const css = getComputedStyle(node)
        const { x, y, width, height } = node.getBoundingClientRect()
        return { bounds: [x, y, width, height], border: css.borderTopColor,
          ring: css.boxShadow, checked: node.getAttribute("aria-checked") === "true" }
      }
      return {
        focus: document.activeElement.dataset.testid ?? null,
        focusVisible: document.activeElement.matches(":focus-visible"),
        groupFocus: read("group").matches(":has(:focus-visible)"),
        bareFocus: read("bare").matches(":has(:focus-visible)"),
        paint: Object.fromEntries(["group", "wrapped", "invalid", "bare-switch", "outside"].map(id => [id, paint(id)])),
      }
    })
    await page.screenshot({ path: path.join(output, `browser-${style}-${mode}-${phase}.png`) })
    states.push({ phase, ...result })
  }
  const [initial, peer, wrapped, checked, invalid, bare, outside, pointer] = states
  assert.deepEqual(states.map(state => state.focus), [null, "peer", "wrapped", "wrapped", "invalid", "bare-switch", "outside", "wrapped"])
  assert.deepEqual(states.map(state => state.focusVisible), [false, true, true, true, true, true, true, false])
  assert.deepEqual(states.map(state => state.groupFocus), [false, true, true, true, true, false, false, false])
  assert.deepEqual(states.map(state => state.bareFocus), [false, false, false, false, false, true, false, false])
  for (const state of states) {
    assert.equal(state.paint["invalid"].ring, initial.paint["invalid"].ring)
    assert.equal(state.paint["invalid"].border, initial.paint["invalid"].border)
    assert.equal(state.paint.outside.ring, initial.paint.outside.ring)
    assert.equal(state.paint.outside.border, initial.paint.outside.border)
  }
  assert.notEqual(peer.paint.group.ring, initial.paint.group.ring)
  assert.notEqual(peer.paint.group.border, initial.paint.group.border)
  assert.equal(wrapped.paint.group.ring, peer.paint.group.ring)
  assert.equal(invalid.paint.group.ring, peer.paint.group.ring)
  assert.equal(checked.paint.group.ring, peer.paint.group.ring)
  assert.equal(bare.paint.group.ring, initial.paint.group.ring)
  assert.equal(outside.paint.group.ring, initial.paint.group.ring)
  assert.equal(pointer.paint.group.ring, initial.paint.group.ring)
  // A zero-spread CSS layer can still serialize in box-shadow.
  const hasFocusRing = paint => / 0px 0px 0px 3px(?:,|$)/.test(paint.ring)
  assert.equal(hasFocusRing(peer.paint.wrapped), false)
  assert.equal(hasFocusRing(wrapped.paint.wrapped), true)
  assert.notEqual(wrapped.paint.wrapped.border, initial.paint.wrapped.border)
  assert.equal(checked.paint.wrapped.ring, wrapped.paint.wrapped.ring)
  assert.equal(hasFocusRing(pointer.paint.wrapped), false)
  assert.equal(hasFocusRing(bare.paint["bare-switch"]), true)
  assert.notEqual(bare.paint["bare-switch"].border, initial.paint["bare-switch"].border)
  assert.equal(checked.paint.wrapped.checked, true)
  assert.equal(pointer.paint.wrapped.checked, false)
  return { style, mode, states }
}

let browser
try {
  await server.listen()
  await fs.mkdir(output, { recursive: true })
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe" })
  const reports = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const page = await browser.newPage({ viewport: { width: 320, height: 190 }, deviceScaleFactor: 1 })
      reports.push(await capture(page, style, mode))
      await page.close()
    }
  }
  const inputs = ["reference/switch-field-label.html", "reference/switch-field-label.tsx",
    "reference/capture-switch-field-label.mjs", "reference/generate.mjs", "reference/package-lock.json",
    "upstream/base/field.tsx", "upstream/base/switch.tsx", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "upstream/themes.ts"]
  const sources = Object.fromEntries(await Promise.all(inputs.map(async name => [
    name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex"),
  ])))
  const { commit } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const report = { commit, browser: browser.version(), sources, reports }
  await fs.writeFile(path.join(output, "browser.json"), JSON.stringify(report, null, 2) + "\n")
  console.log(`Switch/FieldLabel reference: ${reports.length} windows and ${reports.reduce((n, r) => n + r.states.length, 0)} states`)
} finally {
  await browser?.close()
  await server.close()
}
