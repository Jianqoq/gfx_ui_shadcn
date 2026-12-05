import assert from "node:assert/strict"
import { execFile } from "node:child_process"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { isDeepStrictEqual, promisify } from "node:util"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const reference = import.meta.dirname
const repo = path.dirname(reference)
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/checkbox-group"))
const exe = process.argv[3] && path.resolve(process.argv[3])
const stepFile = "tests/fixtures/checkbox-group.json"
const steps = JSON.parse(await fs.readFile(path.join(repo, stepFile), "utf8"))
const run = promisify(execFile)
const ids = ["parent", "alpha", "beta", "gamma", "one", "two"]
const captures = ["initial", "select-all", "clear-except-disabled", "disable-group", "enable-item"]
const port = 4424

async function hash(file) {
  return createHash("sha256").update(await fs.readFile(path.resolve(repo, file))).digest("hex")
}
async function hashes(files) {
  return Object.fromEntries(await Promise.all(files.map(async file => [file, await hash(file)])))
}

async function capture(page, style, mode, directory) {
  await page.goto("http://127.0.0.1:" + port + "/checkbox-group.html?style=" + style + "&mode=" + mode)
  const item = id => page.getByTestId(id)
  await item("parent").waitFor()
  const states = []
  for (const { phase, patch, click, reset } of steps) {
    if (patch) await page.evaluate(patch => window.patchCheckboxGroup(patch), patch)
    if (click) {
      const { x, y, width, height } = await item(click).boundingBox()
      await page.mouse.click(x + width / 2, y + height / 2)
    }
    if (reset) await item("form").evaluate(form => form.reset())
    const state = await page.evaluate(ids => {
      const controls = ids.map(id => document.querySelector('[data-testid="' + id + '"]'))
      const form = document.querySelector('[data-testid="form"]')
      const read = window.checkboxGroupReport()
      const links = controls[0].getAttribute("aria-controls").split(" ").map(id => {
        const input = document.getElementById(id)
        return input?.previousElementSibling?.dataset.testid ?? null
      })
      return {
        ...read, links, focused: document.activeElement?.dataset.testid ?? null,
        entries: [...new FormData(form).entries()],
        items: controls.map(node => {
          const input = node.nextElementSibling
          const { x, y, width, height } = node.getBoundingClientRect()
          return {
            id: node.dataset.testid, bounds: [x, y, width, height], checked: node.getAttribute("aria-checked"),
            disabled: node.getAttribute("aria-disabled") === "true", inputChecked: input.checked,
            inputMixed: input.indeterminate, inputDisabled: input.matches(":disabled"), value: input.value,
          }
        }),
      }
    }, ids)
    states.push({ phase, ...state })
    if (captures.includes(phase)) {
      await page.screenshot({ path: path.join(directory, "browser-" + phase + ".png"), animations: "disabled" })
    }
  }
  const at = phase => states.find(state => state.phase === phase)
  assert.deepEqual(at("select-all").values[0], ["alpha", "beta", "gamma"])
  assert.deepEqual(at("clear-except-disabled").values[0], ["gamma"])
  assert.deepEqual(at("restore-partial").values[0], ["beta", "gamma"])
  assert.deepEqual(at("cancel-checkbox").events, [["checked", "alpha", true]])
  assert.deepEqual(at("cancel-group").values[0], ["gamma"])
  assert.deepEqual(at("controlled-proposal").values[1], ["one"])
  assert.deepEqual(at("controlled-accept").values[1], ["one", "two"])
  assert.ok(at("click-disabled-item").items.find(item => item.id === "gamma").inputDisabled)
  assert.deepEqual(at("click-disabled-item").events, [])
  assert.ok(!at("enable-item").items.find(item => item.id === "gamma").inputDisabled)
  assert.ok(at("enable-item").entries.some(([, value]) => value === "gamma"))
  assert.ok(!at("clear-enabled-item").values[0].includes("gamma"))
  assert.deepEqual(at("initial").links, ["alpha", "beta", "gamma"])
  assert.ok(states.every(state => state.entries.every(([key]) => key !== "master")))
  return states
}

const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["checkbox-group.html"] },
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
  const browserSources = await hashes(["reference/checkbox-group.html", "reference/checkbox-group.tsx",
    "reference/capture-checkbox-group.mjs", "reference/package-lock.json", "reference/generate.mjs",
    "reference/document-theme.ts", "upstream/base/checkbox.tsx", "upstream/build/shadcn-tailwind-4.23.0.css", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "upstream/themes.ts", stepFile])
  const nativeExecutable = exe && await hash(exe)
  const nativeSources = exe ? await hashes(["Cargo.lock", "src/checkbox.rs", "src/checkbox/root.rs",
    "src/checkbox/group.rs", "src/checkbox/group/model.rs", "src/checkbox/group/member.rs", "src/checkbox/group/selection.rs", "src/checkbox/group/tests.rs",
    "src/field/item.rs", "src/field.rs", "src/scoped.rs", "src/checkable/model.rs", "src/checkable/model/tests.rs", "src/checkbox/paint.rs", "examples/checkbox_group.rs", "tools/compare_checkbox_group.py", "tools/compare_checkbox_paint.py", "tools/png_pixels.py", stepFile]) : {}
  const scenes = [], mismatches = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const directory = path.join(output, style + "-" + mode)
    await fs.mkdir(directory, { recursive: true })
    const page = await browser.newPage({ viewport: { width: 200, height: 122 }, deviceScaleFactor: 1 })
    const web = await capture(page, style, mode, directory)
    await page.close()
    const scene = { style, mode, browser: web }
    scenes.push(scene)
    if (!exe) continue
    const { stdout, stderr } = await run(exe, [], {
      cwd: repo, timeout: 60000, windowsHide: true,
      env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_CHECKBOX_GROUP_ARTIFACTS: directory },
    })
    await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
    scene.native = JSON.parse(await fs.readFile(path.join(directory, "native.json"), "utf8"))
    assert.equal(scene.native.length, web.length)
    for (const [index, state] of web.entries()) {
      const native = scene.native[index]
      for (const [key, value] of Object.entries(state)) {
        if (!isDeepStrictEqual(native[key], value)) {
          mismatches.push({ style, mode, phase: state.phase, key, browser: value, native: native[key] })
        }
      }
    }
  }
  if (exe) assert.equal(await hash(exe), nativeExecutable)
  const report = { upstream, chromium: browser.version(), browserSources, nativeSources,
    nativeExecutable, scenes, statePairs: exe ? scenes.length * steps.length : 0, mismatches }
  await fs.writeFile(path.join(output, "summary.json"), JSON.stringify(report, null, 2) + "\n")
  if (mismatches.length) {
    console.error(JSON.stringify(mismatches.slice(0, 10), null, 2))
    process.exitCode = 1
  } else {
    console.log(exe ? report.statePairs + " Checkbox group state pairs match" :
      scenes.length + " Chromium Checkbox group profiles captured")
  }
} finally {
  await browser?.close()
  await server.close()
}
