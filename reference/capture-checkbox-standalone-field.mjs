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
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/checkbox-standalone-field"))
const exe = process.argv[3] && path.resolve(process.argv[3])
const run = promisify(execFile)
const stepsFile = "tests/fixtures/checkbox-standalone-field.json"
const steps = JSON.parse(await fs.readFile(path.join(repo, stepsFile), "utf8"))
const ids = ["agreement"]
const captures = new Set(["initial", "submit-empty", "server-errors", "custom-validity", "disable-invalid-field"])
const port = 4428

async function capture(page, profile, directory) {
  await page.goto(`http://127.0.0.1:${port}/checkbox-standalone-field.html?${new URLSearchParams(profile)}`)
  const item = id => page.getByTestId(id)
  await item("agreement").waitFor()
  const states = []
  for (const { phase, patch, click, key, validate } of steps) {
    if (patch) await page.evaluate(patch => window.patchValidation(patch), patch)
    if (click) {
      const { x, y, width, height } = await item(click).boundingBox()
      await page.mouse.click(x + width / 2, y + height / 2)
    }
    if (key) await page.keyboard.press(key)
    if (validate) await page.evaluate(() => window.validateCheckboxField())
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    const state = await page.evaluate(ids => {
      const byId = id => document.querySelector('[data-testid="' + id + '"]')
      const attributes = node => Object.fromEntries(
        ["disabled", "valid", "invalid", "dirty", "touched", "filled", "focused"].map(
          name => [name, node.hasAttribute("data-" + name)]))
      const field = byId("field-root")
      const error = byId("error")
      return {
        ...window.checkboxValidationReport(),
        field: attributes(field),
        focus: document.activeElement?.dataset.testid ?? null,
        entries: [...new FormData(byId("form")).entries()],
        error: error ? [...error.querySelectorAll("li")].map(el => el.textContent).filter(Boolean) : [],
        errorText: error?.textContent || null,
        inputs: ids.map(id => {
          const checkbox = byId(id)
          const input = checkbox.parentElement.querySelector("input[type=checkbox]")
          const { x, y, width, height } = checkbox.getBoundingClientRect()
          return {
            id, focusVisible: checkbox.matches(":focus-visible"), bounds: [x, y, width, height], ariaChecked: checkbox.getAttribute("aria-checked"),
            ariaInvalid: checkbox.getAttribute("aria-invalid") === "true",
            describesError: !!error && checkbox.getAttribute("aria-describedby")?.split(" ").includes(error.id) === true,
            checked: input.checked, disabled: input.disabled, required: input.required,
            valueMissing: input.validity.valueMissing, customError: input.validity.customError,
            valid: input.validity.valid, name: input.name,
          }
        }),
      }
    }, ids)
    states.push({ phase, ...state })
    if (captures.has(phase)) await page.screenshot({ path: path.join(directory, `browser-${phase}.png`), animations: "disabled" })
  }
  const at = phase => states.find(state => state.phase === phase)
  assert.equal(at("select-before-submit").validation.length, profile.validation === "onChange" ? 1 : 0)
  assert.deepEqual(at("repeat-server-errors").error, ["Server rejected agreement", "Try again"])
  assert.deepEqual(at("submit-empty").submits, [])
  assert.deepEqual(at("submit-valid").entries, [["alerts", "yes"]])
  assert.deepEqual(at("submit-valid").submits, [{ alerts: true }])
  assert.equal(at("submit-empty").focus, "agreement")
  assert.ok(at("custom-validity").inputs.some(input => input.customError))
  return states
}

await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["checkbox-standalone-field.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const browserSources = Object.fromEntries(await Promise.all([
    "reference/checkbox-standalone-field.html", "reference/checkbox-standalone-field.tsx",
    "reference/capture-checkbox-standalone-field.mjs", "reference/package-lock.json",
    "reference/generate.mjs", "reference/document-theme.ts",
    "upstream/base/button.tsx", "upstream/base/checkbox.tsx", "upstream/base/field.tsx", "upstream/build/shadcn-tailwind-4.23.0.css",
    "upstream/styles/nova.css", "upstream/styles/vega.css", stepsFile,
  ].map(async file => [file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")])))
  const nativeExecutable = exe && createHash("sha256").update(await fs.readFile(exe)).digest("hex")
  const nativeSources = !exe ? {} : Object.fromEntries(await Promise.all([
    "Cargo.lock", "src/checkbox.rs", "src/checkbox/root.rs", "src/checkbox/group.rs",
    "src/checkbox/field.rs", "src/checkbox/field/task.rs", "src/checkbox/standalone.rs",
    "src/checkable.rs", "src/checkable/model.rs", "src/checkable/form.rs", "src/form.rs",
    "src/form/model.rs", "src/form/model/button.rs", "src/form/validation.rs", "src/field/error.rs",
    "examples/checkbox_standalone_field.rs", "tools/compare_checkbox_field_validation.py",
    "tools/compare_checkbox_paint.py", "tools/png_pixels.py",
  ].map(async file => [file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")])))
  const profiles = [], mismatches = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const validation of ["onSubmit", "onBlur", "onChange"]) {
      const profile = { style, mode, validation }
      const directory = path.join(output, [style, mode, validation].join("-"))
      await fs.mkdir(directory, { recursive: true })
      const page = await browser.newPage({ viewport: { width: 304, height: 162 }, deviceScaleFactor: 1 })
      const states = await capture(page, profile, directory)
      await page.close()
      const result = { ...profile, states }
      if (exe) {
        const { stdout, stderr } = await run(exe, [], {
          cwd: repo, timeout: 60000, windowsHide: true,
          env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode,
            SHADCN_FIELD_VALIDATION: validation, SHADCN_FIELD_ARTIFACTS: directory },
        })
        await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
        const raw = await fs.readFile(path.join(directory, "native.json"))
        const native = JSON.parse(raw)
        result.nativeStateHash = createHash("sha256").update(raw).digest("hex")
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
  }
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const total = profiles.reduce((sum, profile) => sum + profile.states.length, 0)
  await fs.writeFile(path.join(output, "browser.json"), JSON.stringify({
    upstream, chromium: browser.version(), browserSources, nativeSources, nativeExecutable,
    profiles, total, mismatches,
  }, null, 2) + "\n")
  if (mismatches.length) {
    console.error(JSON.stringify(mismatches.slice(0, 12), null, 2))
    process.exitCode = 1
  } else {
    console.log(exe ? `${total} Chrome and DX12 Base Checkbox Field states match` :
      `Captured ${total} Base Checkbox Field states`)
  }
} finally {
  await browser?.close()
  await server.close()
}