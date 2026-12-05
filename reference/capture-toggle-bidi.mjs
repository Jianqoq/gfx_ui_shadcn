import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const artifacts = path.join(repo, "artifacts")
await fs.mkdir(artifacts, { recursive: true })
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["toggle-bidi.html"] },
  server: { host: "127.0.0.1", port: 4304, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 480, height: 210 }, deviceScaleFactor: 1 })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    await page.goto("http://127.0.0.1:4304/toggle-bidi.html?" + new URLSearchParams({ style, mode }))
    const labels = page.locator("[data-bidi-case]")
    await labels.first().waitFor()
    await page.evaluate(() => document.fonts.ready)
    const cases = await labels.evaluateAll(nodes => nodes.map(label => {
      const bounds = label.getBoundingClientRect()
      const item = label.parentElement.getBoundingClientRect()
      const icon = label.previousElementSibling.getBoundingClientRect()
      const clusters = [...new Intl.Segmenter(undefined, { granularity: "grapheme" }).segment(label.textContent)]
        .map(({ index, segment }) => {
          const range = new Range()
          range.setStart(label.firstChild, index)
          range.setEnd(label.firstChild, index + segment.length)
          const box = range.getBoundingClientRect()
          return { segment, x: box.x - bounds.x, width: box.width }
        })
      const order = clusters.filter(cluster => cluster.segment.trim())
        .sort((a, b) => a.x - b.x).map(cluster => cluster.segment)
      return {
        id: label.dataset.bidiCase, text: label.textContent, order, clusters,
        buttonWidth: item.width, labelWidth: bounds.width,
        iconX: icon.x - item.x, labelX: bounds.x - item.x,
      }
    }))
    const cdp = await page.context().newCDPSession(page)
    await cdp.send("DOM.enable")
    await cdp.send("CSS.enable")
    const { root: document } = await cdp.send("DOM.getDocument")
    for (const sample of cases) {
      const { nodeId } = await cdp.send("DOM.querySelector", {
        nodeId: document.nodeId, selector: '[data-bidi-case="' + sample.id + '"]',
      })
      const { fonts } = await cdp.send("CSS.getPlatformFontsForNode", { nodeId })
      sample.fonts = fonts.map(({ familyName, postScriptName, glyphCount }) =>
        ({ familyName, postScriptName, glyphCount }))
      assert.ok(sample.fonts.length > 0)
      assert.equal(sample.id.startsWith("rtl"), sample.iconX > sample.labelX)
    }
    assert.equal(cases.length, 8)
    assert.deepEqual(errors, [])
    reports.push({ style, mode, cases })
    await page.screenshot({ path: path.join(artifacts, ["browser-toggle-bidi", style, mode].join("-") + ".png") })
    await page.close()
  }
  const paths = [
    "upstream/base/toggle.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/package-lock.json", "reference/generate.mjs", "reference/toggle-bidi.html",
    "reference/toggle-bidi.tsx", "reference/capture-toggle-bidi.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(paths.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")])))
  const evidence = { browser: await browser.version(), sources, reports }
  await fs.writeFile(path.join(repo, "tests/fixtures/toggle-bidi-browser.json"),
    JSON.stringify(evidence, null, 2) + "\n")
  console.log(reports.length + " Toggle bidi scenes / " +
    reports.reduce((count, report) => count + report.cases.length, 0) + " label layouts")
} finally {
  await browser?.close()
  await server.close()
}
