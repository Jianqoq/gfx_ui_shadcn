// Primitive-only samples isolate rasterization from component paint.
import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"

const root = import.meta.dirname
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs") })
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const viewport = { width: 640, height: 220 }
  const page = await browser.newPage({ viewport, deviceScaleFactor: 1 })
  const samples = [
    ["cancel", "Cancel", 14, 20, 500, 24, 24],
    ["title", "Are you absolutely sure?", 16, 24, 500, 24, 64],
    ["description", "This action cannot be undone.", 14, 20, 400, 24, 104],
    ["fractional", "Cancel", 14, 20, 500, 24.5, 144.5],
  ]
  const ids = []
  const font = path.join(root, "../assets/Inter.ttf").replaceAll("\\", "/")
  let html = `<!doctype html><style>
    @font-face{font-family:Inter;src:url('/@fs/${font}');font-weight:100 900;font-display:block}
    body{margin:0}div{position:absolute;font-family:Inter;box-sizing:border-box}</style>`
  for (const mode of ["light", "dark"]) {
    const dark = mode === "dark"
    html += `<div style="left:${dark ? 320 : 0}px;top:0;width:320px;height:220px;background:${dark ? "rgb(10,10,10)" : "white"}">`
    for (const [id, text, size, line, weight, x, y] of samples) {
      const color = id === "description" ? (dark ? 163 : 115) : (dark ? 250 : 23)
      ids.push(`${mode}-${id}`)
      html += `<div data-testid="${mode}-${id}" style="left:${x}px;top:${y}px;font-size:${size}px;line-height:${line}px;font-weight:${weight};color:rgb(${color},${color},${color})">${text}</div>`
    }
    html += "</div>"
  }
  // Navigating to the gallery before setContent left its Vite reload connection alive.
  const fixture = "http://127.0.0.1:4185/__text-clarity-fixture"
  await page.route(fixture, route => route.fulfill({ contentType: "text/html", body: html }))
  await page.goto(fixture)
  const metrics = await page.evaluate(async () => {
    await document.fonts.ready
    await new Promise(resolve => requestAnimationFrame(resolve))
    return [...document.querySelectorAll("[data-testid]")].map(node => {
      const { x, y, width, height } = node.getBoundingClientRect()
      return { id: node.dataset.testid, box: { x, y, width, height } }
    })
  })
  assert.deepEqual(metrics.map(row => row.id), ids, "Capture must contain only the eight primitive samples")
  for (const { id, box } of metrics) {
    assert.ok(box.x > 0 && box.y > 0 && box.x + box.width < viewport.width &&
      box.y + box.height < viewport.height, `${id} must fit within the screenshot`)
  }
  assert.equal(await page.evaluate(() => [...document.fonts].some(face =>
    face.family === "Inter" && face.status === "loaded")), true)
  const artifacts = path.join(root, "../artifacts")
  await fs.mkdir(artifacts, { recursive: true })
  await page.screenshot({ path: path.join(artifacts, "browser-text-clarity.png") })
  await fs.writeFile(path.join(artifacts, "browser-text-clarity.json"), JSON.stringify(metrics, null, 2) + "\n")
  console.log("Isolated browser text: exact Inter file, 14/16px, 400/500, both colors and fractional positions")
} finally {
  await browser?.close()
  await server.close()
}
