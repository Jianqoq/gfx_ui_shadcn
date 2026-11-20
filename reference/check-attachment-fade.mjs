import assert from "node:assert/strict"
import { writeFile } from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-fade"),
  optimizeDeps: { entries: [path.join(root, "attachment.html")] },
  server: { port: 4249, strictPort: true },
})
await server.listen()
let browser
const reports = []
const samples = [0, 1, 2, 4, 7, 9, 11, 12, 15, 19, 22, 23, 24, 50, 100, 175, 176, 177, 180, 184, 187, 188, 190, 192, 195, 197, 198, 199]
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const page = await browser.newPage({ viewport: { width: 440, height: 160 }, reducedMotion: "reduce" })
      await page.goto("http://127.0.0.1:4249/attachment.html?style=" + style + "&mode=" + mode)
      await page.getByTestId("group").waitFor()
      const report = { style, mode, phases: [] }
      const row = await page.evaluateHandle(() => {
        const reference = document.querySelector('[data-testid="group"]')
        const wrapper = document.createElement("div")
        Object.assign(wrapper.style, { backgroundColor: "rgb(21,61,101)", display: "grid", gridTemplateColumns: "200px 200px", gap: "16px", padding: "8px" })
        for (const dir of ["ltr", "rtl"]) {
          const group = reference.cloneNode(false)
          group.dir = dir
          group.dataset.testid = "fade-" + dir
          group.style.width = "200px"
          const child = document.createElement("div")
          Object.assign(child.style, { width: "150px", flexShrink: 0, height: "40px", backgroundColor: "rgb(201,41,81)" })
          group.append(child)
          wrapper.append(group)
        }
        document.body.replaceChildren(wrapper)
        return wrapper
      })
      for (const [name, width, offset] of [
        ["fresh", 150, 0], ["start", 248, 0], ["middle", 248, 24], ["end", 248, 48],
        ["short-shrunk", 150, null], ["long-start", 500, 0], ["filled", 500, 120],
        ["long-shrunk", 150, null],
      ]) {
        const geometry = await row.evaluate(async (wrapper, { width, offset }) => {
          for (const group of wrapper.children) {
            group.firstElementChild.style.width = width + "px"
            if (offset !== null) group.scrollLeft = group.dir === "rtl" ? -offset : offset
          }
          for (let i = 0; i < 4; i++) await new Promise(requestAnimationFrame)
          return Array.from(wrapper.children, group => Math.abs(group.scrollLeft))
        }, { width, offset })
        assert.deepEqual(geometry, Array(2).fill(offset ?? 0))
        const phase = { name, offset: offset ?? 0, pixels: [] }
        for (const direction of ["ltr", "rtl"]) {
          const screenshot = await page.getByTestId("fade-" + direction).screenshot()
          phase.pixels.push(await page.evaluate(async ({ png, samples }) => {
            const image = new Image()
            image.src = "data:image/png;base64," + png
            await image.decode()
            const canvas = document.createElement("canvas")
            canvas.width = image.width
            canvas.height = image.height
            const ctx = canvas.getContext("2d")
            ctx.drawImage(image, 0, 0)
            const line = ctx.getImageData(0, Math.floor(image.height / 2), image.width, 1).data
            return samples.map(x => Array.from(line.slice(x * 4, x * 4 + 3)))
          }, { png: screenshot.toString("base64"), samples }))
        }
        report.phases.push(phase)
      }
      reports.push(report)
      await row.dispose()
      await page.close()
    }
  }
  const lines = reports.map(report => JSON.stringify(report))
  const output = '{\n  "browser":' + JSON.stringify(await browser.version()) + ',\n  "samples":' + JSON.stringify(samples) + ',\n  "reports":[\n    ' + lines.join(',\n    ') + '\n  ]\n}\n'
  await writeFile(path.resolve(root, "../tests/fixtures/attachment-fade-browser.json"), output)
  console.log("Captured", reports.length * 8 * 2 * samples.length, "official Attachment RGB samples")
} finally {
  await browser?.close()
  await server.close()
}
