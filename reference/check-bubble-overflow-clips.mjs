// Compare both pointer targeting and painted pixels with the actual official BubbleContent.
import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.resolve(root, "../artifacts")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-bubble-overflow-clips"),
  optimizeDeps: { entries: [path.join(root, "bubble-overflow-clips.html")] },
  server: { port: 4306, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 878, height: 285 }, deviceScaleFactor: 1 })
  const profiles = []
  const background = [232, 235, 239, 255]
  const targetColor = [217, 55, 125, 255]
  const flowColor = [36, 149, 98, 255]
  let canonical
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto("http://127.0.0.1:4306/bubble-overflow-clips.html?" + new URLSearchParams({ style, mode }))
    await page.locator('[data-case="positioned-subtree"]').waitFor()
    const raw = await page.evaluate(() => [...document.querySelectorAll("[data-case]")].map(section => {
      const surface = section.querySelector("[data-inner]")
      const positioned = section.querySelector("[data-positioned]")
      const flow = section.querySelector("[data-normal]")
      const leaf = section.querySelector("[data-positioned-leaf]")
      const bounds = element => element.getBoundingClientRect()
      const rs = bounds(section)
      const inside = bounds(surface)
      const target = bounds(positioned)
      const row = bounds(flow)
      const probes = [
        { name: "positioned", x: target.x + 5, y: target.y + 5, node: leaf ?? positioned },
        { name: "normal-inside", x: row.x + 8, y: row.y + 4, node: flow },
        { name: "normal-outside", x: inside.right + 4, y: row.y + 4, node: flow },
      ].map(({ name, x, y, node }) => ({
        name, x: Math.floor(x), y: Math.floor(y), hit: node.contains(document.elementFromPoint(x, y)),
      }))
      return {
        id: section.dataset.case,
        origin: [rs.x, rs.y],
        probes,
        position: [target.x - rs.x, target.y - rs.y, target.width, target.height],
        block: positioned.offsetParent?.hasAttribute("data-inner") ? "inner"
          : positioned.offsetParent?.hasAttribute("data-middle") ? "middle" : "shell",
      }
    }))
    const shot = await page.screenshot({ animations: "disabled" })
    const pixels = await page.evaluate(async ({ bytes, raw }) => {
      const image = await createImageBitmap(new Blob([new Uint8Array(bytes)], { type: "image/png" }))
      const canvas = new OffscreenCanvas(image.width, image.height)
      const ctx = canvas.getContext("2d")
      ctx.drawImage(image, 0, 0)
      return raw.map(row => row.probes.map(({ x, y }) => [...ctx.getImageData(x, y, 1, 1).data]))
    }, { bytes: [...shot], raw })
    const cases = raw.map((entry, i) => {
      const { origin, ...row } = entry
      row.probes = row.probes.map(({ name, x, y, hit }, j) => ({ name, x: x - origin[0], y: y - origin[1], hit, pixel: pixels[i][j] }))
      const escape = ["static-inner", "nested-static-clips", "positioned-subtree"].includes(row.id)
      const block = row.id === "positioned-content" ? "inner" : row.id === "positioned-middle" ? "middle" : "shell"
      assert.equal(row.block, block)
      assert.deepEqual(row.probes.map(p => p.hit), [escape, true, false], row.id + " pointer")
      assert.deepEqual(row.probes.map(p => p.pixel), [escape ? targetColor : background, flowColor, background], row.id + " paint")
      return row
    })
    if (canonical) assert.deepEqual(cases, canonical)
    canonical = cases
    profiles.push({ style, mode })
    if (process.argv.includes("--capture")) {
      await fs.mkdir(artifacts, { recursive: true })
      await fs.writeFile(path.join(artifacts, "browser-bubble-overflow-clips-" + style + "-" + mode + ".png"), shot)
    }
    console.log(style, mode, "18 painted and hit-tested samples")
  }
  const sources = {}
  for (const name of ["base/bubble.tsx", "styles/nova.css", "styles/vega.css"]) {
    const relative = "upstream/" + name
    sources[relative] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", relative))).digest("hex")
  }
  await fs.writeFile(path.resolve(root, "../tests/fixtures/bubble-overflow-clips-browser.json"), JSON.stringify({ sources, profiles, cases: canonical }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
