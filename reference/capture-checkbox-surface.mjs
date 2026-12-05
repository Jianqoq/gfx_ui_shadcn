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
const repo = path.resolve(reference, "..")
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/checkbox-surface"))
const exe = process.argv[3] && path.resolve(process.argv[3])
const ids = ["primary", "disabled", "read-only", "clipped"]
const stepsName = "tests/fixtures/checkbox-surface.json"
const steps = JSON.parse(await fs.readFile(path.join(repo, stepsName), "utf8"))
const run = promisify(execFile)
const port = 4396

async function hashes(names) {
  return Object.fromEntries(await Promise.all(names.map(async name => [
    name, createHash("sha256").update(await fs.readFile(path.resolve(repo, name))).digest("hex"),
  ])))
}

async function browserScene(page, style, mode, directory) {
  await page.goto("http://127.0.0.1:" + port + "/checkbox-surface.html?style=" + style + "&mode=" + mode)
  await page.getByRole("checkbox", { name: "primary", exact: true }).waitFor()
  const bounds = await Promise.all(ids.map(async id => {
    const { x, y, width, height } = await page.getByTestId(id).boundingBox()
    return [x, y, width, height]
  }))
  const states = []
  for (const { name, point, key, focus } of steps) {
    if (point) await page.mouse.click(...point)
    if (focus) await page.getByTestId(focus).focus()
    if (key) await page.keyboard.press(key)
    const result = await page.evaluate(ids => {
      const control = id => document.querySelector('[data-testid="' + id + '"]')
      return {
        checked: ids.map(id => control(id).getAttribute("aria-checked") === "true"),
        focus: ids.find(id => document.activeElement === control(id)) ?? null,
        changes: JSON.parse(control("changes").textContent),
      }
    }, ids)
    states.push({ name, ...result })
    if (["initial", "corner", "space"].includes(name)) {
      await page.screenshot({ path: path.join(directory, "browser-" + name + ".png"),
        animations: "disabled" })
    }
  }
  assert.deepEqual(states.map(state => state.changes[0]), [0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 6, 7, 7])
  assert.deepEqual(states.map(state => state.changes[3]), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1])
  assert.ok(states.every(state => state.checked[1] && state.checked[2] &&
    state.changes[1] === 0 && state.changes[2] === 0))
  assert.equal(states.find(state => state.name === "tab-past-disabled").focus, "read-only")
  assert.equal(states.find(state => state.name === "focus-disabled").focus, "disabled")
  return { bounds, states }
}

const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["checkbox-surface.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
let chromiumBrowser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  chromiumBrowser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const browserSources = await hashes(["reference/checkbox-surface.html", "reference/checkbox-surface.tsx",
    "reference/capture-checkbox-surface.mjs", "reference/package-lock.json", "reference/generate.mjs",
    "reference/document-theme.ts", "upstream/base/checkbox.tsx", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "upstream/themes.ts", stepsName])
  const nativePath = exe && (await hashes([exe]))[exe]
  const nativeInputs = ["Cargo.lock", "src/checkbox.rs", "src/checkable.rs", "src/checkable/hit_area.rs",
    "src/checkable/model.rs", "src/interaction.rs", "examples/checkbox_surface.rs", "tests/checkbox_surface.rs",
    stepsName]
  const nativeSources = exe ? await hashes(nativeInputs) : {}
  const scenes = []
  const mismatches = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const directory = path.join(output, style + "-" + mode)
    await fs.mkdir(directory, { recursive: true })
    const page = await chromiumBrowser.newPage({ viewport: { width: 240, height: 132 }, deviceScaleFactor: 1 })
    const browser = await browserScene(page, style, mode, directory)
    await page.close()
    const scene = { style, mode, browser }
    scenes.push(scene)
    if (!exe) continue
    const { stdout, stderr } = await run(exe, [], { cwd: repo, timeout: 55000, windowsHide: true,
      env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_CHECKBOX_ARTIFACTS: directory } })
    await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
    const native = JSON.parse(await fs.readFile(path.join(directory, "native.json"), "utf8"))
    scene.native = native
    assert.deepEqual(native.bounds, browser.bounds)
    assert.equal(native.states.length, browser.states.length)
    for (const [index, state] of browser.states.entries()) {
      assert.equal(native.states[index].name, state.name)
      for (const key of ["checked", "focus", "changes"]) {
        if (JSON.stringify(state[key]) !== JSON.stringify(native.states[index][key])) {
          mismatches.push({ style, mode, name: state.name, key,
            browser: state[key], native: native.states[index][key] })
        }
      }
    }
  }
  if (exe) assert.equal((await hashes([exe]))[exe], nativePath)
  const summary = {
    upstream, chromium: chromiumBrowser.version(), browserSources, nativeSources,
    nativeExecutable: nativePath, scenes, statePairs: exe ? scenes.length * steps.length : 0, mismatches,
  }
  await fs.writeFile(path.join(output, "comparison.json"), JSON.stringify(summary, null, 2) + "\n")
  if (mismatches.length > 0) {
    console.error(JSON.stringify(mismatches.slice(0, 12), null, 2))
    process.exitCode = 1
  } else {
    if (exe) {
      const baseline = scenes[0].browser
      for (const scene of scenes) assert.deepEqual(scene.browser, baseline)
      const { scenes: _scenes, ...evidence } = summary
      const receipt = { ...evidence, profiles: scenes.map(({ style, mode }) => ({ style, mode })),
        ...baseline }
      await fs.writeFile(path.join(output, "summary.json"), JSON.stringify(receipt, null, 2) + "\n")
    }
    console.log("Checkbox surface: " + scenes.length + " profiles, " +
      (exe ? summary.statePairs + " state pairs match" : scenes.length * steps.length + " Chromium states captured"))
  }
} finally {
  await chromiumBrowser?.close()
  await server.close()
}