import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "attachment.html"
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-wheel-timing"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4269, strictPort: true },
})
await server.listen()

let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  for (const reducedMotion of ["reduce", "no-preference"]) {
    const page = await browser.newPage({ viewport: { width: 900, height: 900 }, reducedMotion })
    for (const [name, deltas, expected] of [
      ["single", [230], 272],
      ["small", [9], 0],
      ["burst", [70, 70, 70], 272],
      ["edge", [600], 476],
      ["reflow", [230], 188],
    ]) {
      await page.goto("http://127.0.0.1:4269/" + entry)
      const group = page.getByTestId("group")
      const box = await group.boundingBox()
      await page.mouse.move(box.x + 40, box.y + 14)
      await group.evaluate(el => {
        window.groupWheelTimeline = new Promise(resolve => el.addEventListener("wheel", () => {
          const start = performance.now()
          const samples = []
          const record = () => {
            const elapsed = performance.now() - start
            const offset = el.scrollLeft
            if (samples.at(-1)?.[1] !== offset) samples.push([Math.round(elapsed), offset])
            if (elapsed < 850) requestAnimationFrame(record)
            else resolve(samples)
          }
          record()
        }, { once: true, passive: true }))
      })
      for (let i = 0; i < deltas.length; i++) {
        await page.mouse.wheel(deltas[i], 0)
        if (name === "burst" && i < 2) {
          const [minimum, maximum] = i === 0 ? [53, 64] : [100, 115]
          await page.waitForFunction(({ minimum, maximum }) => {
            const offset = document.querySelector('[data-testid="group"]').scrollLeft
            return offset >= minimum && offset <= maximum
          }, { minimum, maximum }, { timeout: 2000 })
        }
      }
      if (name === "reflow") {
        await page.waitForFunction(() => {
          const offset = document.querySelector('[data-testid="group"]').scrollLeft
          return offset >= 231 && offset <= 248
        }, {}, { timeout: 2000 })
        await group.evaluate(el => {
          for (const item of el.children) item.style.width = "180px"
        })
      }
      const timeline = await page.evaluate(() => window.groupWheelTimeline)
      const offsets = timeline.map(([, value]) => value)
      assert.equal(offsets.at(-1), expected, JSON.stringify({ name, timeline }))
      if (name === "edge") {
        assert.deepEqual(offsets, [476])
      } else if (name === "reflow") {
        assert.equal(offsets[0], 230)
        assert(offsets.includes(224), JSON.stringify(timeline))
      } else {
        if (name === "single") {
          assert.equal(offsets[0], 230)
          assert(timeline.at(-1)[0] >= 115 && timeline.at(-1)[0] <= 260)
          assert(offsets.some(offset => offset > 237 && offset < 265))
        } else if (name === "small") {
          assert.equal(offsets[0], 9)
          assert(offsets.some(offset => offset > 1 && offset < 6))
        } else {
          assert.equal(offsets[0], 70)
          assert(offsets.some(offset => offset >= 53 && offset <= 64))
          assert(offsets.some(offset => offset > 191 && offset < 259))
        }
      }
      console.log(JSON.stringify({ reducedMotion, name, timeline }))
    }
    await page.close()
  }
} finally {
  await browser?.close()
  await server.close()
}
