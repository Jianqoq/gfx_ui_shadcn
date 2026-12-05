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
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/checkbox-async-validation"))
const exe = process.argv[3] && path.resolve(process.argv[3])
const stepsFile = "tests/fixtures/checkbox-async-validation.json"
const steps = JSON.parse(await fs.readFile(path.join(repo, stepsFile), "utf8"))
const run = promisify(execFile)
const port = 4426
const captures = new Set(["settle-missing", "ignore-old-result-during-delay", "newest-success-clears-error"])

async function hashFiles(paths) {
  return Object.fromEntries(await Promise.all(paths.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
}

async function capture(page, style, mode, directory) {
  await page.clock.install()
  await page.goto(`http://127.0.0.1:${port}/checkbox-async-validation.html?style=${style}&mode=${mode}`)
  const items = id => page.getByTestId(id)
  await items("a").waitFor()
  const states = []
  for (const { phase, click, resolve, requests, settleDelay } of steps) {
    if (click) {
      const { x, y, width, height } = await items(click).boundingBox()
      await page.mouse.click(x + width / 2, y + height / 2)
    }
    if (resolve) await page.evaluate(([id, error]) => window.resolveCheckboxValidation(id, error), resolve)
    await page.clock.runFor(requests === 2 || requests === 3 || settleDelay ? 950 : 16)
    if (requests) assert.equal(await page.evaluate(() => window.asyncCheckboxReport().calls.length), requests)
    const state = await page.evaluate(() => {
      const byId = id => document.querySelector('[data-testid="' + id + '"]')
      const field = byId("field")
      const error = byId("error")
      return {
        ...window.asyncCheckboxReport(),
        focus: document.activeElement?.dataset.testid ?? null,
        invalid: field.hasAttribute("data-invalid"),
        valid: field.hasAttribute("data-valid"),
        error: error?.textContent || null,
        entries: [...new FormData(byId("form")).entries()],
        items: ["a", "b"].map(id => {
          const root = byId(id)
          const input = root.nextElementSibling
          const { x, y, width, height } = root.getBoundingClientRect()
          return {
            id, bounds: [x, y, width, height],
            checked: root.getAttribute("aria-checked"),
            invalid: root.getAttribute("aria-invalid") === "true",
            describes: !!error && root.getAttribute("aria-describedby")?.split(" ").includes(error.id),
            missing: input.validity.valueMissing,
            customError: input.validity.customError,
          }
        }),
      }
    })
    states.push({ phase, ...state })
    if (captures.has(phase)) await page.screenshot({ path: path.join(directory, `browser-${phase}.png`), animations: "disabled" })
  }
  const byPhase = name => states.find(state => state.phase === name)
  assert.deepEqual(byPhase("submit-missing-while-pending").submissions, [{ alerts: [] }])
  assert.equal(byPhase("first-change-debounced").calls.length, 1)
  assert.equal(byPhase("second-change-restarts-delay").calls.length, 1)
  assert.deepEqual(byPhase("only-latest-burst-starts").calls[1], ["a", "b"])
  assert.equal(byPhase("ignore-old-result-during-delay").error, "Select A")
  assert.equal(byPhase("ignore-out-of-order-error").error, null)
  assert.deepEqual(byPhase("finish-latest-submit").submissions, [{ alerts: [] }, { alerts: ["b", "a"] }])
  return states
}

await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"), optimizeDeps: { entries: ["checkbox-async-validation.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const browserSources = await hashFiles([
    "reference/checkbox-async-validation.html", "reference/checkbox-async-validation.tsx",
    "reference/capture-checkbox-async-validation.mjs", "reference/package-lock.json",
    "reference/generate.mjs", "reference/document-theme.ts", "upstream/base/checkbox.tsx",
    "upstream/base/field.tsx", "upstream/base/button.tsx", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "upstream/build/shadcn-tailwind-4.23.0.css", stepsFile,
  ])
  const nativeExecutable = exe && createHash("sha256").update(await fs.readFile(exe)).digest("hex")
  const nativeSources = exe ? await hashFiles([
    "Cargo.lock", "examples/checkbox_async_validation.rs", "src/checkbox.rs", "src/checkbox/group.rs",
    "src/checkbox/group/field.rs", "src/checkbox/field.rs", "src/checkbox/field/task.rs", "src/checkbox/group/model.rs",
    "src/checkbox/root.rs", "src/checkable/model.rs", "src/checkable/form.rs", "src/form.rs",
    "src/form/model.rs", "src/form/model/button.rs", "src/form/validation.rs",
    "src/checkbox/field/task/tests.rs", "tools/compare_checkbox_async_validation.py",
    "tools/compare_checkbox_paint.py", "tools/png_pixels.py",
  ]) : {}
  const profiles = [], mismatches = []
  const frameHashes = {}
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const directory = path.join(output, style + "-" + mode)
    await fs.mkdir(directory, { recursive: true })
    const page = await browser.newPage({ viewport: { width: 260, height: 130 }, deviceScaleFactor: 1 })
    const states = await capture(page, style, mode, directory)
    await page.close()
    const profile = { style, mode, states }
    if (exe) {
      const { stdout, stderr } = await run(exe, [], {
        cwd: repo, timeout: 60000, windowsHide: true,
        env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_ASYNC_CHECKBOX_ARTIFACTS: directory },
      })
      await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
      const raw = await fs.readFile(path.join(directory, "native.json"))
      const native = JSON.parse(raw)
      profile.nativeStateHash = createHash("sha256").update(raw).digest("hex")
      assert.equal(native.length, states.length)
      for (const phase of captures) for (const kind of ["browser", "native"]) {
        const file = `${style}-${mode}/${kind}-${phase}.png`
        frameHashes[file] = createHash("sha256").update(await fs.readFile(path.join(output, file))).digest("hex")
      }
      states.forEach((state, i) => {
        for (const [key, expected] of Object.entries(state)) {
          if (!isDeepStrictEqual(expected, native[i][key])) {
            mismatches.push({ style, mode, phase: state.phase, key, expected, actual: native[i][key] })
          }
        }
      })
    }
    profiles.push(profile)
  }
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const total = profiles.reduce((sum, profile) => sum + profile.states.length, 0)
  await fs.writeFile(path.join(output, "summary.json"), JSON.stringify({
    upstream, chromium: browser.version(), browserSources, nativeSources, nativeExecutable, profiles, total, mismatches, frameHashes,
  }, null, 2) + "\n")
  if (mismatches.length) {
    console.error(JSON.stringify(mismatches.slice(0, 12), null, 2))
    process.exitCode = 1
  } else {
    console.log(exe ? `${total} Chromium and DX12 async Checkbox states match` : `Captured ${total} Chromium async Checkbox states`)
  }
} finally {
  await browser?.close()
  await server.close()
}