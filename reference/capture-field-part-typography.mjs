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
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/field-inherited-typography"))
const executable = process.argv[3] && path.resolve(process.argv[3])
const size = { width: 410, height: 276 }
const phases = ["initial", "invalid", "override", "theme"]
const run = promisify(execFile)
const digest = bytes => createHash("sha256").update(bytes).digest("hex")
const port = 4470
async function hashes(directory, paths) {
  return Object.fromEntries(await Promise.all(paths.map(async file =>
    [file, digest(await fs.readFile(path.join(directory, file)))])))
}

async function browserStates(page, profile, output) {
  await page.goto("http://127.0.0.1:" + port + "/field-part-typography.html?" + new URLSearchParams(profile))
  await page.waitForFunction(() => Boolean(window.setFieldTypography))
  await page.evaluate(() => document.fonts.ready)
  const readings = []
  for (const phase of phases) {
    await page.evaluate(value => window.setFieldTypography(value), phase)
    const text = await page.locator("[data-testid]").evaluateAll(nodes => {
      const canvas = document.createElement("canvas")
      canvas.width = canvas.height = 1
      const pixels = canvas.getContext("2d", { willReadFrequently: true })
      return nodes.map(node => {
        const bounds = node.getBoundingClientRect()
        const style = getComputedStyle(node)
        const fill = value => {
          pixels.clearRect(0, 0, 1, 1)
          pixels.fillStyle = value
          pixels.fillRect(0, 0, 1, 1)
          return Array.from(pixels.getImageData(0, 0, 1, 1).data).slice(0, 3)
        }
        let opacity = 1
        for (let ancestor = node; ancestor; ancestor = ancestor.parentElement) {
          opacity *= Number(getComputedStyle(ancestor).opacity)
        }
        return {
          id: node.dataset.testid,
          bounds: [bounds.x, bounds.y, bounds.width, bounds.height],
          lineHeight: Number.parseFloat(style.lineHeight),
          size: Number.parseFloat(style.fontSize),
          weight: Number(style.fontWeight),
          rgb: fill(style.color),
          background: fill(getComputedStyle(document.querySelector("main")).backgroundColor),
          opacity,
        }
      })
    })
    await page.screenshot({ path: path.join(output, "browser-" + phase + ".png") })
    readings.push({ phase, text })
  }
  return readings
}

await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  configLoader: "native",
  cacheDir: path.join(output, "vite"), optimizeDeps: { entries: ["field-part-typography.html"] },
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
    const page = await browser.newPage({ viewport: size, deviceScaleFactor: 1 })
    const states = await browserStates(page, profile, directory)
    await page.close()
    const result = { ...profile, states }
    if (executable) {
      const { stdout, stderr } = await run(executable, [], {
        cwd: repo, timeout: 30000, windowsHide: true,
        env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_FIELD_TYPOGRAPHY_ARTIFACTS: directory },
      })
      await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
      const bytes = await fs.readFile(path.join(directory, "native.json"))
      const native = JSON.parse(bytes)
      assert.equal(native.length, states.length)
      for (const [i, state] of states.entries()) {
        assert.equal(native[i].phase, state.phase)
        for (const text of state.text) {
          const nativeBounds = native[i].bounds[text.id]
          if (!nativeBounds || Math.abs(nativeBounds[3] - text.lineHeight) > 0.02) {
            mismatches.push({ ...profile, phase: state.phase, id: text.id, lineHeight: text.lineHeight, nativeBounds })
          }
        }
        const title = state.text.find(text => text.id === "title").bounds
        const explicit = state.text.find(text => text.id === "explicit").bounds
        const nativeTitle = native[i].bounds.title
        const nativeExplicit = native[i].bounds.explicit
        const gap = explicit[0] - title[0] - title[2]
        const nativeGap = nativeExplicit[0] - nativeTitle[0] - nativeTitle[2]
        if (Math.abs(title[0] - nativeTitle[0]) > 0.02 || Math.abs(gap - nativeGap) > 0.02) {
          mismatches.push({ ...profile, phase: state.phase, titleX: title[0], nativeTitleX: nativeTitle[0], gap, nativeGap })
        }
      }
      result.nativeStateHash = digest(bytes)
      result.native = native
      result.frames = await hashes(directory, phases.flatMap(phase =>
        ["browser-" + phase + ".png", "native-" + phase + ".png"]))
    }
    profiles.push(result)
  }
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const states = profiles.reduce((total, profile) => total + profile.states.length, 0)
  const textStates = profiles.reduce((total, profile) =>
    total + profile.states.reduce((sum, state) => sum + state.text.length, 0), 0)
  await fs.writeFile(path.join(output, "summary.json"), JSON.stringify({
    upstream, chromium: browser.version(), states, textStates, profiles, mismatches,
    browserSources: await hashes(repo, [
      "reference/capture-field-part-typography.mjs", "reference/field-part-typography.html",
      "reference/field-part-typography.tsx", "reference/package-lock.json", "reference/generate.mjs",
      "reference/document-theme.ts", "upstream/base/field.tsx", "upstream/styles/nova.css",
      "upstream/styles/vega.css", "upstream/build/shadcn-tailwind-4.23.0.css",
    ]),
    nativeSources: executable ? await hashes(repo, [
      "Cargo.lock", "examples/field_part_typography.rs", "src/field/container.rs", "src/field/error.rs",
      "src/field/separator.rs", "src/field/text.rs", "src/field/typography.rs",
      "tests/field_typography.rs",
    ]) : null,
    nativeExecutable: executable ? digest(await fs.readFile(executable)) : null,
  }, null, 2) + "\n")
  assert.deepEqual(mismatches, [])
  console.log(states + " Field typography states, " + textStates + " text readings" +
    (executable ? ", all Chromium/DX12 line heights match" : ", Chromium reference"))
} finally {
  await browser?.close()
  await server.close()
}
