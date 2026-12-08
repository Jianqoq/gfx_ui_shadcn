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
const fixture = "tests/fixtures/field-child-width.json"
const steps = JSON.parse(await fs.readFile(path.join(repo, fixture), "utf8"))
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/field-responsive-width"))
const executable = process.argv[3] && path.resolve(process.argv[3])
const port = 4468
const run = promisify(execFile)
const ids = [
  "group", "responsive", "automatic", "explicit", "wrapper", "nested",
  "vertical", "vertical-default", "horizontal", "horizontal-default", "horizontal-content",
]
const frames = ["vertical-447", "row-448", "row-checked", "return-to-column"]
const digest = bytes => createHash("sha256").update(bytes).digest("hex")

async function hashes(directory, files) {
  return Object.fromEntries(await Promise.all(files.map(async file =>
    [file, digest(await fs.readFile(path.join(directory, file)))])))
}

async function browserStates(page, profile, directory) {
  await page.goto("http://127.0.0.1:" + port + "/field-child-width.html?" + new URLSearchParams(profile))
  await page.getByTestId("automatic").waitFor()
  const states = []
  for (const { phase, ...layout } of steps) {
    await page.evaluate(values => window.setFieldWidthLayout(values), layout)
    await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))))
    const entries = await page.evaluate(ids => ids.map(id => {
      const node = document.querySelector('[data-testid="' + id + '"]')
      const { x, y, width, height } = node.getBoundingClientRect()
      const checked = node.getAttribute("aria-checked")
      return { id, bounds: [x, y, width, height], checked: checked === null ? null : checked === "true" }
    }), ids)
    const width = id => entries.find(item => item.id === id).bounds[2]
    const content = layout.width - 4
    assert.equal(width("group"), layout.width)
    assert.equal(width("automatic"), content < 448 ? content : layout.checked ? 16 : 2)
    assert.equal(width("explicit"), layout.explicit)
    assert.equal(width("nested"), 16)
    assert.equal(width("vertical-default"), content)
    assert.equal(width("horizontal-default"), 16)
    const top = id => entries.find(item => item.id === id).bounds[1]
    assert.equal(top("horizontal-content"), top("horizontal"))
    assert.equal(top("horizontal-default"), top("horizontal") + 1)
    states.push({ phase, entries })
    if (frames.includes(phase)) {
      await page.screenshot({ path: path.join(directory, "browser-" + phase + ".png") })
    }
  }
  return states
}

await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  configLoader: "native",
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["field-child-width.html"] },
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
    const page = await browser.newPage({ viewport: { width: 520, height: 234 }, deviceScaleFactor: 1 })
    const states = await browserStates(page, profile, directory)
    await page.close()
    const result = { ...profile, states }
    if (executable) {
      const { stdout, stderr } = await run(executable, [], {
        cwd: repo, timeout: 30000, windowsHide: true,
        env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_FIELD_CHILD_WIDTH_ARTIFACTS: directory },
      })
      await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
      const raw = await fs.readFile(path.join(directory, "native.json"))
      const native = JSON.parse(raw)
      assert.equal(native.length, states.length)
      for (const [index, expected] of states.entries()) {
        assert.equal(native[index].phase, expected.phase)
        for (const [slot, reference] of expected.entries.entries()) {
          const actual = native[index].entries[slot]
          const geometryMatches = reference.bounds.every((value, axis) => Math.abs(value - actual.bounds[axis]) <= 0.02)
          if (reference.id !== actual.id || reference.checked !== actual.checked || !geometryMatches) {
            mismatches.push({ ...profile, phase: expected.phase, expected: reference, actual })
          }
        }
      }
      result.nativeStateHash = digest(raw)
      result.frames = await hashes(directory, frames.flatMap(phase =>
        ["browser-" + phase + ".png", "native-" + phase + ".png"]))
    }
    profiles.push(result)
  }
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const total = profiles.reduce((sum, profile) => sum + profile.states.length, 0)
  await fs.writeFile(path.join(output, "summary.json"), JSON.stringify({
    upstream, chromium: browser.version(), total, elementStates: total * ids.length, profiles, mismatches,
    browserSources: await hashes(repo, [
      "reference/capture-field-child-width.mjs", "reference/field-child-width.html", "reference/field-child-width.tsx",
      "reference/package-lock.json", "reference/generate.mjs", "reference/document-theme.ts", fixture,
      "upstream/base/field.tsx", "upstream/base/checkbox.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
      "upstream/build/shadcn-tailwind-4.23.0.css",
    ]),
    nativeSources: executable ? await hashes(repo, [
      "Cargo.lock", "examples/field_child_width.rs", "src/field.rs", "src/field/container.rs",
      "src/field/children.rs", "src/data.rs", "src/scoped.rs", "tests/field_layout.rs",
      "src/checkbox/root.rs", "src/checkbox/paint.rs", fixture,
    ]) : {},
    nativeExecutable: executable && digest(await fs.readFile(executable)),
  }, null, 2) + "\n")
  if (mismatches.length) {
    console.error(JSON.stringify(mismatches.slice(0, 12), null, 2))
    process.exitCode = 1
  } else {
    console.log(executable
      ? total + " Chromium and DX12 Field layouts match (" + total * ids.length + " component states)"
      : "Captured " + total + " browser Field layouts")
  }
} finally {
  await browser?.close()
  await server.close()
}
