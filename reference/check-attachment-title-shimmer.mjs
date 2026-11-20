import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"
import { captureTitlePixels } from "./attachment-title-pixels.mjs"

const root = import.meta.dirname
const entry = "attachment.html"
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-title-shimmer"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4249, strictPort: true },
})
await server.listen()
let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  for (const [style, mode, direction, reducedMotion] of [
    ["nova", "light", "ltr", "no-preference"],
    ["vega", "dark", "rtl", "no-preference"],
    ["nova", "dark", "ltr", "reduce"],
    ["vega", "light", "rtl", "reduce"],
  ]) {
    const page = await browser.newPage({ viewport: { width: 900, height: 900 }, reducedMotion })
    await page.goto("http://127.0.0.1:4249/" + entry + "?style=" + style + "&mode=" + mode)
    await page.getByTestId("h-default-title").waitFor()
    const result = await page.evaluate(async direction => {
      await document.fonts.ready
      document.documentElement.dir = direction
      const title = document.querySelector('[data-testid="h-default-title"]')
      const colors = ["rgb(150, 10, 20)", "rgb(20, 25, 170)"]
      const spans = ["Report", ".pdf"].map((text, i) => {
        const span = document.createElement("span")
        span.textContent = text
        span.style.color = colors[i]
        return span
      })
      const uri = "http://www.w3.org/2000/svg"
      const icon = document.createElementNS(uri, "svg")
      Object.assign(icon.style, { width: "16px", height: "12px", color: "rgb(30, 150, 60)" })
      const rectangle = document.createElementNS(uri, "rect")
      rectangle.setAttribute("width", "14")
      rectangle.setAttribute("height", "11")
      rectangle.setAttribute("fill", "currentColor")
      icon.append(rectangle)
      title.replaceChildren(...spans, icon)
      const settle = () => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
      async function change(state) {
        window.attachmentCommand("state:" + state)
        await settle()
      }
      function paint() {
        const css = getComputedStyle(title)
        return {
          gradient: css.backgroundImage !== "none",
          font: [css.fontFamily, css.fontWeight, css.fontSize],
          image: css.backgroundSize,
          direction: css.animationDirection,
          duration: css.animationDuration,
          timing: css.animationTimingFunction,
          iterations: css.animationIterationCount,
          fills: spans.map(span => getComputedStyle(span).webkitTextFillColor),
          svg: getComputedStyle(rectangle).fill,
          animations: title.getAnimations().length,
        }
      }
      const meter = document.createElement("span")
      Object.assign(meter.style, { display: "inline-block", width: "3ch" })
      title.append(meter)
      const threeCh = meter.getBoundingClientRect().width
      meter.remove()
      const baseline = paint()
      await change("uploading")
      const uploading = paint()
      const first = title.getAnimations()[0]
      const sampled = []
      if (first) {
        first.pause()
        for (const time of [0, 500, 1000, 1500]) {
          first.currentTime = time
          await settle()
          sampled.push(Number.parseFloat(getComputedStyle(title).backgroundPositionX))
        }
      }
      await change("processing")
      const processing = paint()
      const sameCycle = title.getAnimations()[0] === first
      const processingTime = title.getAnimations()[0]?.currentTime ?? null
      await change("done")
      const done = paint()
      await change("uploading")
      const restarted = title.getAnimations()[0] !== first
      return { baseline, uploading, processing, sameCycle, processingTime, done, restarted, sampled, threeCh }
    }, direction)
    const ordinary = ["rgb(150, 10, 20)", "rgb(20, 25, 170)"]
    for (const simulated of [result.baseline, result.uploading, result.processing, result.done]) {
      assert.equal(simulated.svg, "rgb(30, 150, 60)")
      assert.deepEqual(simulated.font, ["Inter, sans-serif", "500", "14px"])
    }
    for (const plain of [result.baseline, result.done]) {
      assert.equal(plain.animations, 0)
      assert.equal(plain.gradient, false)
      assert.deepEqual(plain.fills, ordinary)
    }
    assert.ok(Math.abs(result.threeCh - 27.109375) < 0.04, result.threeCh.toString())
    assert.equal(result.sameCycle, true)
    if (reducedMotion === "reduce") {
      for (const plain of [result.uploading, result.processing]) {
        assert.equal(plain.animations, 0)
        assert.equal(plain.gradient, false)
        assert.deepEqual(plain.fills, ordinary)
      }
      assert.equal(result.restarted, false)
      assert.deepEqual(result.sampled, [])
    } else {
      for (const active of [result.uploading, result.processing]) {
        assert.equal(active.animations, 1)
        assert.equal(active.gradient, true)
        assert.deepEqual(active.fills, ["rgba(0, 0, 0, 0)", "rgba(0, 0, 0, 0)"])
        assert.equal(active.direction, direction === "rtl" ? "reverse" : "normal")
        assert.equal(active.duration, "2s")
        assert.equal(active.timing, "linear")
        assert.equal(active.iterations, "infinite")
        assert.ok(Math.abs(Number.parseFloat(active.image.split("+")[1]) - 134.223) < 0.05, active.image)
      }
      assert.equal(result.processingTime, 1500)
      assert.equal(result.restarted, true)
      assert.deepEqual(result.sampled, direction === "rtl" ? [0, 25, 50, 75] : [100, 75, 50, 25])
    }
    console.log(style, mode, direction, reducedMotion, "Attachment title composition and cycle matched")
    if (process.argv.includes("--capture-pixels")) {
      const suffix = reducedMotion === "reduce" ? "reduce" : direction
      await captureTitlePixels(page, [style, mode, suffix].join("-"), direction, reducedMotion === "reduce")
    }
    await page.close()
  }
} finally {
  await browser?.close()
  await server.close()
}
