// Record the pinned Base components' retained layout and grapheme-level line breaks.
import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const capture = process.argv.includes("--capture")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-breadcrumb-wrap"),
  optimizeDeps: { entries: [path.join(root, "breadcrumb-wrap.html")] },
  server: { port: 4338, strictPort: true },
})
const viewport = { width: 560, height: 580 }
const states = [
  { width: 480 }, { width: 148 }, { width: 100 }, { width: 148 },
  { width: "min-content" }, { width: "max-content" },
]
const sources = [
  "upstream/base/breadcrumb.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
]

async function measure(page, width) {
  return page.evaluate(width => {
    const segmenter = new Intl.Segmenter("en", { granularity: "grapheme" })
    const range = document.createRange()
    return Array.from(document.querySelectorAll("[data-wrap-label]"), part => {
      const item = part.parentElement
      const trail = part.closest("nav")
      const intrinsic = typeof width === "string"
      trail.style.width = intrinsic ? "480px" : width + "px"
      item.style.width = intrinsic ? width : ""
      const text = part.firstChild
      const rows = []
      let previousY
      for (const { index, segment } of segmenter.segment(text.data)) {
        range.setStart(text, index)
        range.setEnd(text, index + segment.length)
        const { y } = range.getBoundingClientRect()
        if (y === previousY) rows[rows.length - 1] += segment
        else rows.push(segment)
        previousY = y
      }
      assertBreakWord(part)
      const box = part.getBoundingClientRect()
      return {
        id: part.dataset.wrapLabel, text: text.data, width: box.width, height: box.height,
        rows: rows.map(row => row.trimEnd()),
      }
    })
    function assertBreakWord(part) {
      if (getComputedStyle(part).overflowWrap !== "break-word") {
        throw new Error("Expected inherited break-word on " + part.dataset.wrapLabel)
      }
    }
  }, width)
}

async function ready(page, style, mode) {
  await page.goto("http://127.0.0.1:4338/breadcrumb-wrap.html?" + new URLSearchParams({ style, mode }))
  await page.locator("[data-wrap-label]").first().waitFor()
  await page.evaluate(() => document.fonts.ready)
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport })
  let reference
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await ready(page, style, mode)
    const measured = []
    for (const { width } of states) measured.push({ width, parts: await measure(page, width) })
    const [wide, narrow, tight, restored, min, max] = measured.map(state => state.parts)
    assert.equal(wide.length, 6)
    assert.ok(wide.every(part => part.rows.length === 1))
    assert.ok(tight.some((part, index) => part.rows.length > narrow[index].rows.length))
    assert.deepEqual(narrow, restored)
    assert.equal(min[0].width, max[0].width)
    assert.equal(min[0].rows.length, 1)
    reference ??= measured
    assert.deepEqual(measured, reference, style + "/" + mode)
    profiles.push({ style, mode })
  }

  if (capture) {
    const artifacts = path.resolve(root, "../artifacts")
    await fs.mkdir(artifacts, { recursive: true })
    for (const { style, mode } of profiles) for (const dpr of [1, 1.25, 1.5, 2]) {
      const sample = await browser.newPage({ viewport, deviceScaleFactor: dpr })
      await ready(sample, style, mode)
      assert.deepEqual(await measure(sample, 148), reference[1].parts)
      await sample.screenshot({ path: path.join(artifacts, "browser-breadcrumb-wrap-" + style + "-" + mode + "-" + dpr + ".png") })
      await sample.close()
    }
  }
  const output = { sources: {}, profiles, states: reference }
  for (const file of sources) {
    output.sources[file] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", file))).digest("hex")
  }
  await fs.writeFile(path.resolve(root, "../tests/fixtures/breadcrumb-wrap-browser.json"), JSON.stringify(output, null, 2) + "\n")
  console.log("Breadcrumb wrapping:", profiles.length * states.length * reference[0].parts.length, "Chromium geometry cases")
} finally {
  await browser?.close()
  await server.close()
}
