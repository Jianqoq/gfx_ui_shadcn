import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import { execFile } from "node:child_process"
import { isDeepStrictEqual, promisify } from "node:util"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const reference = import.meta.dirname
const repo = path.dirname(reference)
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/checkbox-field-labels"))
const exe = process.argv[3] && path.resolve(process.argv[3])
const fixture = "tests/fixtures/checkbox-field-labels.json"
const steps = JSON.parse(await fs.readFile(path.join(repo, fixture), "utf8"))
const ids = ["group", "a", "b", "solo"]
const captures = new Set(["initial", "first-label", "restore-local-parts"])
const port = 4430
const run = promisify(execFile)

const digest = data => createHash("sha256").update(data).digest("hex")
async function hashes(paths) {
  return Object.fromEntries(await Promise.all(paths.map(async file =>
    [file, digest(await fs.readFile(path.join(repo, file)))])))
}

async function capture(page, profile, directory) {
  await page.goto("http://127.0.0.1:" + port + "/checkbox-field-labels.html?" + new URLSearchParams(profile))
  const item = id => page.getByTestId(id)
  await item("a").waitFor()
  const cdp = await page.context().newCDPSession(page)
  const result = []
  for (const { phase, patch, click } of steps) {
    if (patch) await page.evaluate(data => window.patchCheckboxLabels(data), patch)
    if (click) {
      const { x, y, width, height } = await item(click).boundingBox()
      await page.mouse.click(x + width / 2, y + height / 2)
    }
    await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))))
    const state = await page.evaluate(ids => {
      const ref = (node, attr) => (node.getAttribute(attr) ?? "").split(/\s+/)
        .map(id => document.getElementById(id)).filter(Boolean)
      const controls = ids.map(id => {
        const node = document.querySelector('[data-testid="' + id + '"]')
        const labels = ref(node, "aria-labelledby")
        const descriptions = ref(node, "aria-describedby")
        const { x, y, width, height } = node.getBoundingClientRect()
        const name = labels.map(label => label.textContent.trim()).join(" ") || node.getAttribute("aria-label")
        return {
          id, name, description: descriptions.map(el => el.textContent.trim()).join(" "),
          labelledBy: labels.map(label => label.dataset.testid),
          describedBy: descriptions.map(description => description.dataset.testid),
          focused: document.activeElement === node,
          checked: node.getAttribute("aria-checked") === null ? null : node.getAttribute("aria-checked") === "true",
          bounds: [x, y, width, height],
        }
      })
      return { values: window.readCheckboxLabels(), controls }
    }, ids)
    const { root } = await cdp.send("DOM.getDocument")
    for (const control of state.controls) {
      const { nodeId } = await cdp.send("DOM.querySelector", {
        nodeId: root.nodeId, selector: '[data-testid="' + control.id + '"]',
      })
      const { nodes } = await cdp.send("Accessibility.getPartialAXTree", { nodeId, fetchRelatives: false })
      const role = control.id === "group" ? "group" : "checkbox"
      assert.equal(nodes[0].role.value, role)
      assert.equal(nodes[0].name.value, control.name)
      assert.equal(nodes[0].description?.value ?? "", control.description)
    }
    result.push({ phase, ...state })
    if (captures.has(phase)) await page.screenshot({ path: path.join(directory, "browser-" + phase + ".png") })
  }
  await cdp.detach()
  const at = phase => result.find(step => step.phase === phase)
  assert.deepEqual(at("initial").controls.map(control => control.name), ["Delivery options", "First channel", "Authored reference", "Standalone"])
  assert.deepEqual(at("first-label").values, ["a"])
  assert.deepEqual(at("second-label").values, ["a", "b"])
  assert.deepEqual(at("group-label").values, ["a", "b"])
  assert.equal(at("remove-label").controls[1].name, "First fallback")
  assert.deepEqual(at("remove-local-description").controls[1].describedBy, ["shared"])
  assert.deepEqual(at("restore-local-parts").controls[1].describedBy, ["shared", "hint-a"])
  assert.deepEqual(at("click-replacement").values, ["b"])
  assert.deepEqual(at("initial").controls[2].describedBy, ["authored", "shared", "hint-b"])
  assert.deepEqual(at("initial").controls[3].describedBy, ["shared", "hint-solo"])
  assert.equal(at("standalone-label").controls[3].checked, true)
  assert.deepEqual(at("click-disabled-label").values, at("disable-first-item").values)
  return result
}

await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["checkbox-field-labels.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe" })
  const browserSources = await hashes([
    "reference/checkbox-field-labels.html", "reference/checkbox-field-labels.tsx", "reference/capture-checkbox-field-labels.mjs",
    "reference/package-lock.json", "reference/generate.mjs", "reference/document-theme.ts", fixture,
    "upstream/base/checkbox.tsx", "upstream/base/label.tsx", "upstream/base/field.tsx",
    "upstream/styles/nova.css", "upstream/styles/vega.css", "upstream/build/shadcn-tailwind-4.23.0.css",
  ])
  const executable = exe && digest(await fs.readFile(exe))
  const nativeSources = exe ? await hashes([
    "Cargo.lock", "src/checkbox.rs", "src/checkbox/root.rs", "src/checkbox/group.rs",
    "src/field.rs", "src/field/root.rs", "src/field/labelable.rs", "src/field/item.rs",
    "src/field/label.rs", "src/field/text.rs", "src/field/error.rs",
    "src/label/link.rs", "src/label/link/model.rs", "src/label/link/relations.rs",
    "examples/checkbox_field_labels.rs", "tools/capture_checkbox_field_uia.ps1", "tools/windows_uia_properties.cs", "tools/compare_checkbox_field_labels.py", fixture,
  ]) : {}
  const profiles = [], mismatches = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const profile = { style, mode }
    const directory = path.join(output, [style, mode].join("-"))
    await fs.mkdir(directory, { recursive: true })
    const page = await browser.newPage({ viewport: { width: 378, height: 208 }, deviceScaleFactor: 1 })
    const states = await capture(page, profile, directory)
    await page.close()
    const result = { ...profile, states }
    if (exe) {
      const { stdout, stderr } = await run(exe, [], {
        // Windows must show the fixture HWND for the UI Automation provider snapshot.
        cwd: repo, timeout: 60000,
        env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_FIELD_LABELS_ARTIFACTS: directory },
      })
      await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
      const raw = await fs.readFile(path.join(directory, "native.json"))
      const native = JSON.parse(raw)
      result.nativeStateHash = digest(raw)
      result.frames = await hashesFrames(directory)
      assert.equal(native.length, states.length)
      states.forEach((state, index) => {
        for (const [key, expected] of Object.entries(state)) {
          if (!isDeepStrictEqual(expected, native[index][key])) {
            mismatches.push({ ...profile, phase: state.phase, key, expected, actual: native[index][key] })
          }
        }
      })
    }
    profiles.push(result)
  }
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const total = profiles.reduce((sum, profile) => sum + profile.states.length, 0)
  await fs.writeFile(path.join(output, "summary.json"), JSON.stringify({
    upstream, chromium: browser.version(), browserSources, nativeSources, nativeExecutable: executable,
    profiles, total, mismatches,
  }, null, 2) + "\n")
  if (mismatches.length) {
    console.error(JSON.stringify(mismatches.slice(0, 8), null, 2))
    process.exitCode = 1
  } else {
    console.log(exe ? total + " Chrome and DX12 Field Label states match" : "Captured " + total + " browser states")
  }
} finally {
  await browser?.close()
  await server.close()
}

async function hashesFrames(directory) {
  const frames = {}
  for (const phase of captures) for (const engine of ["browser", "native"]) {
    const file = engine + "-" + phase + ".png"
    frames[file] = digest(await fs.readFile(path.join(directory, file)))
  }
  return frames
}