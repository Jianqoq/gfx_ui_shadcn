import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const stages = ["initial", "css-rtl", "context-rtl", "both-rtl", "reset"]
const parts = [
  "Breadcrumb", "BreadcrumbItem", "BreadcrumbLink", "BreadcrumbList", "BreadcrumbPage", "BreadcrumbSeparator",
]
const styles = ["nova", "vega"]
for (const style of styles) {
  const file = path.join(root, "generated", style, "breadcrumb")
  const source = await fs.readFile(file + ".tsx", "utf8")
  // The shadcn CLI's install transform has one rule for the source's marked icon.
  // https://github.com/shadcn-ui/ui/blob/main/packages/shadcn/src/utils/transformers/transform-rtl.ts
  assert.equal(source.split("cn-rtl-flip").length, 2)
  await fs.writeFile(file + "-rtl.tsx", source.replace("cn-rtl-flip", "rtl:rotate-180"))
}
const exports = [
  'import * as nova from "../nova/breadcrumb-rtl"',
  'import * as vega from "../vega/breadcrumb-rtl"',
  'const style = new URLSearchParams(location.search).get("style") === "vega" ? vega : nova',
  ...parts.map(part => "export const " + part + " = style." + part),
]
await fs.writeFile(path.join(root, "generated/components/breadcrumb-rtl.tsx"), exports.join("\n"))

const artifacts = path.resolve(root, "../artifacts")
const capture = process.argv.includes("--capture")
if (capture) await fs.mkdir(artifacts, { recursive: true })
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-breadcrumb-rtl"),
  optimizeDeps: { entries: [path.join(root, "breadcrumb-rtl.html")] },
  server: { port: 4328, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage()
  const profiles = []
  for (const style of styles) for (const mode of ["light", "dark"]) for (const [viewport, trailWidth] of [[320, 106], [640, 168]]) {
    await page.setViewportSize({ width: viewport, height: 160 })
    await page.goto("http://127.0.0.1:4328/breadcrumb-rtl.html?" + new URLSearchParams({ style, mode, trailWidth }))
    await page.waitForSelector('[data-phase="initial"]')
    const phases = []
    for (const phase of stages) {
      if (phase !== "initial") {
        await page.evaluate(phase => window.dispatchEvent(new CustomEvent("breadcrumb-direction-phase", { detail: phase })), phase)
        await page.waitForSelector('[data-phase="' + phase + '"]')
      }
      const trails = await page.evaluate(() => Array.from(document.querySelectorAll("[data-trail]"), trail => {
        const origin = trail.getBoundingClientRect()
        const boxes = Object.fromEntries(Array.from(trail.querySelectorAll("[data-probe]"), node => {
          const box = node.getBoundingClientRect()
          return [node.dataset.probe, [box.x - origin.x, box.y - origin.y, box.width, box.height]]
        }))
        const rotation = label => getComputedStyle(trail.querySelector('[data-probe="' + label + '"] svg')).rotate
        return { name: trail.dataset.trail, direction: getComputedStyle(trail).direction, boxes,
          chevron: rotation("default"), custom: rotation("custom") }
      }))
      const rtl = phase === "css-rtl" || phase === "both-rtl"
      assert.deepEqual(trails.map(row => row.direction), [rtl ? "rtl" : "ltr", "ltr"])
      assert.deepEqual(trails.map(row => row.chevron), rtl ? ["180deg", "180deg"] : ["none", "none"])
      for (const [index, row] of trails.entries()) {
        assert.equal(row.custom, "none")
        assert.equal(row.boxes.default[2], 14)
        assert.equal(row.boxes.custom[2], 14)
        assert.equal(row.boxes.last[1] > 0, trailWidth === 106)
        assert.equal(row.boxes.first[0] > row.boxes.second[0], index === 0 && rtl)
      }
      phases.push({ phase, trails })
      if (capture && (phase === "initial" || phase === "css-rtl")) {
        await page.screenshot({ path: path.join(artifacts, ["browser-breadcrumb-rtl", style, mode, viewport, phase].join("-") + ".png") })
      }
    }
    assert.deepEqual(phases[0].trails, phases.at(-1).trails)
    assert.deepEqual(phases[0].trails, phases[2].trails)
    assert.deepEqual(phases[1].trails, phases[3].trails)
    profiles.push({ style, mode, viewport, trailWidth, phases })
    console.log(style, mode, viewport, "CSS direction, context isolation, wrap and chevron matched")
  }

  const sources = {}
  for (const relative of ["upstream/base/breadcrumb.tsx", "upstream/base/direction.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css"]) {
    sources[relative] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", relative))).digest("hex")
  }
  await fs.writeFile(path.resolve(root, "../tests/fixtures/breadcrumb-rtl-browser.json"), JSON.stringify({ sources, profiles }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
