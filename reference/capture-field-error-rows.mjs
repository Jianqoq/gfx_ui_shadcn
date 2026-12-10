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

async function directionPaint(page, file, state, direction) {
  const png = await fs.readFile(file, "base64")
  return page.evaluate(async ({ png, rows, direction, viewport }) => {
    const bytes = Uint8Array.from(atob(png), char => char.charCodeAt(0))
    const image = await createImageBitmap(new Blob([bytes], { type: "image/png" }))
    const canvas = new OffscreenCanvas(image.width, image.height)
    const ctx = canvas.getContext("2d")
    ctx.drawImage(image, 0, 0)
    const data = ctx.getImageData(0, 0, image.width, image.height).data
    const sx = image.width / viewport.width
    const sy = image.height / viewport.height
    const ink = (x0, y0, x1, y1) => {
      let count = 0
      let left = Infinity
      let right = -Infinity
      let top = Infinity
      let bottom = -Infinity
      for (let y = Math.max(0, Math.ceil(y0 * sy)); y < Math.min(image.height, Math.floor(y1 * sy)); y++) {
        for (let x = Math.max(0, Math.ceil(x0 * sx)); x < Math.min(image.width, Math.floor(x1 * sx)); x++) {
          const i = (y * image.width + x) * 4
          if (data[i] - data[i + 1] > 16 && data[i] - data[i + 2] > 8) {
            count++
            left = Math.min(left, x)
            right = Math.max(right, x)
            top = Math.min(top, y)
            bottom = Math.max(bottom, y)
          }
        }
      }
      return { count, left, right, top, bottom }
    }
    return rows.map(({ bounds: [x, y, width, height] }) => {
      const end = x + width
      const sides = [
        ink(x - 20, y, x - 4, y + 20),
        ink(end + 4, y, end + 20, y + 20),
      ]
      const marker = sides[direction === "rtl" ? 1 : 0]
      const markerBounds = marker.count > 0
        ? [marker.left / sx, marker.top / sy, (marker.right + 1) / sx, (marker.bottom + 1) / sy]
        : null
      const lineGaps = []
      for (let start = y; start < y + height; start += 20) {
        const line = ink(x, start, end, Math.min(start + 20, y + height))
        lineGaps.push(line.count === 0 ? null
          : direction === "rtl" ? end - (line.right + 1) / sx : line.left / sx - x)
      }
      return { marker: sides.map(side => side.count), markerBounds, lineGaps }
    })
  }, { png, rows: state.rows, direction, viewport })
}

function validDirectionPaint(rows, direction) {
  const start = direction === "rtl" ? 1 : 0
  return rows.length > 0 && rows.every(({ marker, lineGaps }) =>
    marker[start] >= 4 && marker[1 - start] === 0 &&
    lineGaps.every(gap => gap !== null && Math.abs(gap) <= 4))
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
    headless: false,
  })
  const profiles = [], mismatches = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const profile = { style, mode }
    const directory = path.join(output, style + "-" + mode)
    await fs.mkdir(directory, { recursive: true })
    const page = await browser.newPage({ viewport, deviceScaleFactor: 1 })
    const states = await browserStates(page, profile, directory)
    const directionStates = steps.filter(step => step.direction)
    const result = { ...profile, states, directionPaint: [] }
    for (const { phase, direction } of directionStates) {
      const state = states.find(state => state.phase === phase)
      const paint = await directionPaint(page, path.join(directory, "browser-" + phase + ".png"), state, direction)
      assert.ok(validDirectionPaint(paint, direction), JSON.stringify({ profile, phase, paint }))
      result.directionPaint.push({ phase, direction, browser: paint })
    }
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
      for (const probe of result.directionPaint) {
        const { phase, direction } = probe
        const state = native.find(state => state.phase === phase)
        probe.native = await directionPaint(page, path.join(directory, "native-" + phase + ".png"), state, direction)
        const boundsMatch = probe.native.length === probe.browser.length &&
          probe.native.every((row, index) => row.markerBounds?.every((edge, axis) =>
            Math.abs(edge - probe.browser[index].markerBounds[axis]) <= 1))
        if (!validDirectionPaint(probe.native, direction) || !boundsMatch) {
          mismatches.push({ ...profile, phase, direction, browserPaint: probe.browser, nativePaint: probe.native })
        }
      }
      result.nativeStateHash = digest(raw)
      result.frames = await hashes(directory, steps.filter(step => step.frame).flatMap(step =>
        ["browser-" + step.phase + ".png", "native-" + step.phase + ".png"]))
    }
    await page.close()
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
