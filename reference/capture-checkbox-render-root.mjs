import assert from "node:assert/strict"
import { execFile } from "node:child_process"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { promisify } from "node:util"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const reference = import.meta.dirname
const repo = path.dirname(reference)
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/checkbox-render-root"))
const exe = process.argv[3] && path.resolve(process.argv[3])
const ids = ["native", "custom", "anchor", "default"]
const stepsFile = "tests/fixtures/checkbox-render-root.json"
const steps = JSON.parse(await fs.readFile(path.join(repo, stepsFile), "utf8"))
const run = promisify(execFile)
const port = 4412

async function hash(file) {
  return createHash("sha256").update(await fs.readFile(path.resolve(repo, file))).digest("hex")
}
async function hashes(files) {
  return Object.fromEntries(await Promise.all(files.map(async file => [file, await hash(file)])))
}

async function capture(page, style, mode, directory) {
  await page.goto("http://127.0.0.1:" + port + "/checkbox-render-root.html?style=" + style + "&mode=" + mode)
  const byId = id => page.getByTestId(id)
  await byId("native").waitFor()
  const bounds = await Promise.all(ids.map(async id => {
    const { x, y, width, height } = await byId(id).boundingBox()
    return [x, y, width, height]
  }))
  const states = []
  for (const { name, patch, click, focus, key } of steps) {
    if (patch) await page.evaluate(patch => window.checkboxOptions(patch), patch)
    if (focus) await byId(focus).focus()
    if (click) await page.mouse.click(...click)
    if (key) await page.keyboard.press(key)
    const snapshot = await page.evaluate(ids => {
      const controls = ids.map(id => document.querySelector('[data-testid="' + id + '"]'))
      const form = document.querySelector('[data-testid="form"]')
      return {
        focused: document.activeElement?.dataset.testid ?? null,
        checked: controls.map(node => node.getAttribute("aria-checked")),
        disabled: controls.map(node => node.matches(":disabled") || node.getAttribute("aria-disabled") === "true"),
        events: window.checkboxEvents.splice(0),
        entries: [...new FormData(form).entries()],
        navigated: location.hash === "#destination",
      }
    }, ids)
    states.push({ name, ...snapshot })
    if (["initial", "native-child", "mixed", "disabled-root"].includes(name)) {
      await page.screenshot({ path: path.join(directory, "browser-" + name + ".png"), animations: "disabled" })
    }
  }
  const events = name => states.find(state => state.name === name).events
  assert.deepEqual(events("native-enter"), ["submitter:click", "submit:submitter"])
  assert.deepEqual(events("cancel-enter"), ["native:cancel-enter"])
  assert.deepEqual(events("no-submitter"), [])
  assert.deepEqual(events("disabled-submitter"), [])
  return { bounds, states }
}

const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["checkbox-render-root.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
let browser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const browserSources = await hashes(["reference/checkbox-render-root.html", "reference/checkbox-render-root.tsx",
    "reference/capture-checkbox-render-root.mjs", "reference/package-lock.json", "reference/generate.mjs",
    "reference/document-theme.ts", "upstream/base/checkbox.tsx", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "upstream/themes.ts", stepsFile])
  const nativeSources = exe ? await hashes(["Cargo.lock", "src/checkbox.rs", "src/checkbox/root.rs",
    "src/checkbox/tests.rs", "src/checkbox/paint.rs", "src/checkable/model.rs", "src/form.rs", "src/form/model.rs",
    "src/form/model/button.rs", "src/form/model/implicit.rs", "examples/checkbox_render_root.rs", "tools/compare_checkbox_render_root.py", stepsFile]) : {}
  const nativeExecutable = exe && await hash(exe)
  const scenes = [], mismatches = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const directory = path.join(output, style + "-" + mode)
    await fs.mkdir(directory, { recursive: true })
    const page = await browser.newPage({ viewport: { width: 244, height: 118 }, deviceScaleFactor: 1 })
    const web = await capture(page, style, mode, directory)
    await page.close()
    const scene = { style, mode, browser: web }
    scenes.push(scene)
    if (!exe) continue
    const { stdout, stderr } = await run(exe, [], {
      cwd: repo, timeout: 60000, windowsHide: true,
      env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_CHECKBOX_ROOT_ARTIFACTS: directory },
    })
    await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
    scene.native = JSON.parse(await fs.readFile(path.join(directory, "native.json"), "utf8"))
    assert.deepEqual(scene.native.bounds, web.bounds)
    assert.equal(scene.native.states.length, steps.length)
    for (const [index, state] of web.states.entries()) {
      const native = scene.native.states[index]
      for (const [key, value] of Object.entries(state)) {
        if (JSON.stringify(native[key]) !== JSON.stringify(value)) {
          mismatches.push({ style, mode, step: state.name, key, browser: value, native: native[key] })
        }
      }
    }
  }
  if (exe) assert.equal(await hash(exe), nativeExecutable)
  const summary = { upstream, chromium: browser.version(), browserSources, nativeSources, nativeExecutable,
    scenes, statePairs: exe ? scenes.length * steps.length : 0, mismatches }
  await fs.writeFile(path.join(output, "summary.json"), JSON.stringify(summary, null, 2) + "\n")
  if (mismatches.length) {
    console.error(JSON.stringify(mismatches.slice(0, 14), null, 2))
    process.exitCode = 1
  } else {
    console.log(exe ? summary.statePairs + " authored Checkbox state pairs match" :
      scenes.length + " Chromium Checkbox authored-root scenes captured")
  }
} finally {
  await browser?.close()
  await server.close()
}
