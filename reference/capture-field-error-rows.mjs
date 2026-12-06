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
const fixture = "tests/fixtures/field-error-rows.json"
const steps = JSON.parse(await fs.readFile(path.join(repo, fixture), "utf8"))
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/field-error-retained-rows"))
const executable = process.argv[3] && path.resolve(process.argv[3])
const viewport = { width: 376, height: 152 }
const port = 4469
const run = promisify(execFile)
const digest = bytes => createHash("sha256").update(bytes).digest("hex")
async function hashes(directory, files) {
  return Object.fromEntries(await Promise.all(files.map(async file =>
    [file, digest(await fs.readFile(path.join(directory, file)))])))
}

async function browserStates(page, profile, directory) {
  await page.goto("http://127.0.0.1:" + port + "/field-error-rows.html?" + new URLSearchParams(profile))
  await page.waitForFunction(() => Boolean(window.setFieldErrorFeedback))
  const states = []
  for (const { phase, ids, frame, ...feedback } of steps) {
    const state = await page.evaluate(feedback => {
      window.setFieldErrorFeedback(feedback)
      window.fieldErrorRowIds ??= new WeakMap()
      window.nextFieldErrorRowId ??= 1
      const bounds = node => {
        const { x, y, width, height } = node.getBoundingClientRect()
        return [x, y, width, height]
      }
      const alert = document.querySelector('[data-testid="feedback"][role="alert"]')
      const list = alert?.querySelector("ul")
      return {
        alert: Boolean(alert),
        list: Boolean(list),
        text: alert && !list ? alert.textContent : null,
        rows: Array.from(list?.children ?? [], node => {
          if (!window.fieldErrorRowIds.has(node)) {
            window.fieldErrorRowIds.set(node, window.nextFieldErrorRowId++)
          }
          return { id: window.fieldErrorRowIds.get(node), text: node.textContent, bounds: bounds(node) }
        }),
      }
    }, feedback)
    assert.deepEqual(state.rows.map(row => row.id), ids, phase)
    states.push({ phase, ...state })
    if (frame) await page.screenshot({ path: path.join(directory, "browser-" + phase + ".png") })
  }
  return states
}

function sameFeedback(browser, native) {
  return browser.phase === native.phase && browser.alert === native.alert &&
    browser.list === native.list && browser.text === native.text &&
    browser.rows.length === native.rows.length && browser.rows.every((expected, index) => {
      const row = native.rows[index]
      return row.id === expected.id && row.text === expected.text &&
        row.bounds.every((value, axis) => Math.abs(value - expected.bounds[axis]) <= 0.02)
    })
}

await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["field-error-rows.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const profiles = [], mismatches = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const profile = { style, mode }
    const directory = path.join(output, style + "-" + mode)
    await fs.mkdir(directory, { recursive: true })
    const page = await browser.newPage({ viewport, deviceScaleFactor: 1 })
    const states = await browserStates(page, profile, directory)
    await page.close()
    const result = { ...profile, states }
    if (executable) {
      const { stdout, stderr } = await run(executable, [], {
        cwd: repo, timeout: 30000, windowsHide: true,
        env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_FIELD_ERROR_ROWS_ARTIFACTS: directory },
      })
      await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
      const raw = await fs.readFile(path.join(directory, "native.json"))
      const native = JSON.parse(raw)
      assert.equal(native.length, states.length)
      for (const [index, expected] of states.entries()) {
        if (!sameFeedback(expected, native[index])) {
          mismatches.push({ ...profile, expected, actual: native[index] })
        }
      }
      result.nativeStateHash = digest(raw)
      result.frames = await hashes(directory, steps.filter(step => step.frame).flatMap(step =>
        ["browser-" + step.phase + ".png", "native-" + step.phase + ".png"]))
    }
    profiles.push(result)
  }
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const total = profiles.reduce((sum, profile) => sum + profile.states.length, 0)
  const rowStates = profiles.reduce((sum, profile) =>
    sum + profile.states.reduce((count, state) => count + state.rows.length, 0), 0)
  await fs.writeFile(path.join(output, "summary.json"), JSON.stringify({
    upstream, chromium: browser.version(), total, rowStates, profiles, mismatches,
    browserSources: await hashes(repo, [
      "reference/capture-field-error-rows.mjs", "reference/field-error-rows.html", "reference/field-error-rows.tsx",
      "reference/package-lock.json", "reference/generate.mjs", "reference/document-theme.ts", fixture,
      "upstream/base/field.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
      "upstream/build/shadcn-tailwind-4.23.0.css",
    ]),
    nativeSources: executable ? await hashes(repo, [
      "Cargo.lock", "examples/field_error_rows.rs", "src/field/error.rs", "src/retained_collection.rs", fixture,
    ]) : null,
    nativeExecutable: executable ? digest(await fs.readFile(executable)) : null,
  }, null, 2) + "\n")
  assert.deepEqual(mismatches, [])
  console.log(executable ? total + " Chromium and DX12 FieldError states match (" + rowStates + " row states)"
    : total + " Chromium FieldError states recorded")
} finally {
  await browser?.close()
  await server.close()
}