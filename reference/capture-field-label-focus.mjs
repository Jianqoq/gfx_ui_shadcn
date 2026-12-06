import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import { execFile } from "node:child_process"
import fs from "node:fs/promises"
import path from "node:path"
import { promisify } from "node:util"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const reference = import.meta.dirname
const repo = path.dirname(reference)
const fixture = "tests/fixtures/field-label-focus.json"
const inputs = JSON.parse(await fs.readFile(path.join(repo, fixture), "utf8"))
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/field-label-focus"))
const executable = process.argv[3] && path.resolve(process.argv[3])
const port = 4456
const run = promisify(execFile)
const digest = contents => createHash("sha256").update(contents).digest("hex")
const captures = ["release-label", "disabled-label", "native-mode", "focus-only-again"]

async function hashes(directory, files) {
  return Object.fromEntries(await Promise.all(files.map(async file =>
    [file, digest(await fs.readFile(path.join(directory, file)))])))
}

async function browserStates(page, profile, directory) {
  await page.goto("http://127.0.0.1:" + port + "/field-label-focus.html?" + new URLSearchParams(profile))
  const item = id => page.getByTestId(id)
  await item("label").waitFor()
  const cdp = await page.context().newCDPSession(page)
  const result = []
  for (const { phase, patch, click, down, up, space, tab } of inputs) {
    if (patch) await page.evaluate(data => window.patchFieldLabelFocus(data), patch)
    if (click || down) {
      const { x, y, width, height } = await item(click ?? down).boundingBox()
      await page.mouse.move(x + width / 2, y + height / 2)
      await page.mouse.down()
      if (click) await page.mouse.up()
    }
    if (up) await page.mouse.up()
    if (space) await page.keyboard.press("Space")
    if (tab) await page.keyboard.press("Tab")
    await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))))
    const snapshot = await page.evaluate(() => {
      const element = id => document.querySelector('[data-testid="' + id + '"]')
      const target = element("target"), label = element("label")
      return {
        controls: ["target", "other"].map(id => {
          const node = element(id)
          const { x, y, width, height } = node.getBoundingClientRect()
          return {
            id, focused: document.activeElement === node, visibleFocus: node.matches(":focus-visible"),
            checked: node.getAttribute("aria-checked") === "true",
            disabled: node.getAttribute("aria-disabled") === "true" || node.matches(":disabled"),
            bounds: [x, y, width, height],
          }
        }),
        labelAssociated: target.getAttribute("aria-labelledby") === label.id,
        nativeLabel: label.tagName === "LABEL",
        nestedClicks: window.fieldNestedClicks(),
        nestedFocused: element("nested") !== null && document.activeElement === element("nested"),
      }
    })
    if (captures.includes(phase)) {
      const { root } = await cdp.send("DOM.getDocument")
      const { nodeId } = await cdp.send("DOM.querySelector", { nodeId: root.nodeId, selector: '[data-testid="target"]' })
      const { nodes } = await cdp.send("Accessibility.getPartialAXTree", { nodeId, fetchRelatives: false })
      assert.equal(nodes[0].role.value, "checkbox")
      assert.equal(nodes[0].name.value, "Delivery notices")
      snapshot.targetName = nodes[0].name.value
      await page.screenshot({ path: path.join(directory, "browser-" + phase + ".png") })
    }
    result.push({ phase, ...snapshot })
  }
  await cdp.detach()
  const at = phase => result.find(snapshot => snapshot.phase === phase)
  assert.equal(at("press-label").controls[1].focused, true)
  assert.equal(at("release-label").controls[0].checked, false)
  assert.equal(at("release-label").controls[0].visibleFocus, profile.targetKind === "button")
  assert.equal(at("from-keyboard-focus").controls[0].visibleFocus, true)
  assert.equal(at("disabled-label").controls[1].focused, true)
  assert.equal(at("native-mode").controls[0].checked, true)
  assert.equal(at("nested-action").nestedClicks, 1)
  assert.equal(at("nested-action").nestedFocused, false)
  assert.equal(at("nested-action").controls[1].focused, true)
  assert.equal(at("nested-label-caption").controls[0].focused, true)
  assert.equal(at("nested-label-caption").controls[0].checked, false)
  return result
}

await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["field-label-focus.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const profiles = [], mismatches = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const targetKind of ["span", "button"]) {
    const profile = { style, mode, targetKind }
    const directory = path.join(output, [style, mode, targetKind].join("-"))
    await fs.mkdir(directory, { recursive: true })
    const page = await browser.newPage({ viewport: { width: 276, height: 126 }, deviceScaleFactor: 1 })
    const states = await browserStates(page, profile, directory)
    await page.close()
    const result = { ...profile, states }
    if (executable) {
      const { stdout, stderr } = await run(executable, [], {
        // Show the fixture window so UI Automation can resolve the owned HWND.
        cwd: repo, timeout: 45000,
        env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_FOCUS_TARGET_KIND: targetKind, SHADCN_FIELD_LABEL_FOCUS_ARTIFACTS: directory },
      })
      await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
      const raw = await fs.readFile(path.join(directory, "native.json"))
      const native = JSON.parse(raw)
      assert.equal(native.length, states.length)
      for (const [index, expected] of states.entries()) {
        try {
          assert.deepEqual(native[index], expected)
        } catch {
          mismatches.push({ ...profile, phase: expected.phase, expected, actual: native[index] })
        }
      }
      result.nativeStateHash = digest(raw)
      result.frames = await hashes(directory, captures.flatMap(phase =>
        ["browser-" + phase + ".png", "native-" + phase + ".png"]))
    }
    profiles.push(result)
  }
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const total = profiles.reduce((sum, profile) => sum + profile.states.length, 0)
  await fs.writeFile(path.join(output, "summary.json"), JSON.stringify({
    upstream, chromium: browser.version(), total, profiles, mismatches,
    browserSources: await hashes(repo, [
      "reference/capture-field-label-focus.mjs", "reference/field-label-focus.html", "reference/field-label-focus.tsx",
      "reference/package-lock.json", "reference/generate.mjs", "reference/document-theme.ts", fixture,
      "upstream/base/field.tsx", "upstream/base/label.tsx", "upstream/base/checkbox.tsx",
      "upstream/styles/nova.css", "upstream/styles/vega.css", "upstream/build/shadcn-tailwind-4.23.0.css",
    ]),
    nativeSources: executable ? await hashes(repo, [
      "Cargo.lock", "examples/field_label_focus.rs", "src/field.rs", "src/field/label.rs",
      "src/field/labelable.rs", "src/label.rs", "src/label/link.rs", "src/label/link/model.rs", "src/checkbox/root.rs",
      "tools/capture_checkbox_field_uia.ps1", "tools/windows_uia_properties.cs", fixture,
    ]) : {},
    nativeExecutable: executable && digest(await fs.readFile(executable)),
  }, null, 2) + "\n")
  if (mismatches.length) {
    console.error(JSON.stringify(mismatches.slice(0, 8), null, 2))
    process.exitCode = 1
  } else {
    console.log(executable ? total + " Chromium and DX12 Field label focus states match" : "Captured " + total + " browser focus states")
  }
} finally {
  await browser?.close()
  await server.close()
}