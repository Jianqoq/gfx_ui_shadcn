import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate-slider.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  server: { host: "127.0.0.1", port: 4284, strictPort: true },
})
const artifacts = path.join(repo, "artifacts")
await fs.mkdir(artifacts, { recursive: true })
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const [orientation, css] of [["horizontal", "ltr"], ["horizontal", "rtl"], ["vertical", "ltr"]]) {
      const page = await browser.newPage({ viewport: { width: 400, height: 260 }, deviceScaleFactor: 1 })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      await page.goto("http://127.0.0.1:4284/slider-direction.html?" + new URLSearchParams({ style, mode, css, orientation }))
      await page.waitForFunction(() => typeof window.setFirst === "function")
      const inputs = page.getByRole("slider")
      assert.equal(await inputs.count(), 2)
      const phases = []
      const read = async (label, screenshot = false) => {
        await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
        phases.push({
          label,
          ...await page.evaluate(() => {
            const box = node => {
              const { x, y, width, height } = node.getBoundingClientRect()
              return [x, y, width, height]
            }
            return {
              control: box(document.querySelector('[data-testid="control"]')),
              direction: getComputedStyle(document.querySelector('[data-testid="control"]')).direction,
              range: box(document.querySelector('[data-slot="slider-range"]')),
              thumbs: Array.from(document.querySelectorAll('[data-slot="slider-thumb"]'), thumb => {
                const input = thumb.querySelector("input")
                return { box: box(thumb), value: Number(input.getAttribute("aria-valuenow")), focused: input === document.activeElement }
              }),
              events: window.readEvents(),
            }
          }),
        })
        if (screenshot) {
          await page.screenshot({ path: path.join(artifacts, ["browser-slider-direction", style, mode, css, orientation, label].join("-") + ".png") })
        }
      }
      await read("initial", true)
      await inputs.nth(0).focus()
      await page.keyboard.press("ArrowRight")
      await read("first-right")
      await inputs.nth(1).focus()
      await page.keyboard.press("ArrowRight")
      await read("second-right")
      await inputs.nth(0).focus()
      await page.evaluate(() => window.setFirst("rtl"))
      await read("first-switch", true)
      await page.keyboard.press("ArrowRight")
      await read("first-reversed")
      await page.evaluate(() => window.setControl("ltr"))
      await inputs.nth(1).focus()
      await page.keyboard.press("ArrowRight")
      await read("second-switch")
      const control = await page.getByTestId("control").boundingBox()
      const point = orientation === "horizontal"
        ? [control.x + control.width * 0.4, control.y + control.height * 0.5]
        : [control.x + control.width * 0.5, control.y + control.height * 0.6]
      await page.mouse.click(...point)
      await read("track-ltr", true)
      await page.evaluate(() => window.resetControlRtl())
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
      await page.mouse.click(...point)
      await read("track-rtl")
      const flipped = css === "rtl" ? "ltr" : "rtl"
      const step = async (name, direction, setter, screenshot = false) => {
        const previous = phases.at(-1).events
        await page.evaluate(({setter, direction}) => window[setter](direction), { setter, direction })
        await read(name, screenshot)
        assert.deepEqual(phases.at(-1).events, previous, name)
      }
      await step("ancestor-flip", flipped, "setOuter", true)
      await step("local-override", css, "setLocal")
      await step("local-reset", undefined, "setLocal")
      await step("ancestor-restore", css, "setOuter")
      await inputs.nth(0).focus()
      await page.keyboard.press("ArrowRight")
      await read("after-layout-right")
      assert.ok(phases[0].thumbs.every(thumb => thumb.box[2] > 0 && thumb.box[3] > 0))
      assert.deepEqual(errors, [])
      reports.push({ style, mode, css, orientation, phases })
      await page.close()
    }
  }
  const paths = [
    "upstream/base/slider.tsx", "upstream/base/direction.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/package-lock.json", "reference/generate-slider.mjs", "reference/slider-direction.html", "reference/slider-direction.tsx", "reference/capture-slider-direction.mjs",
    ...["control/SliderControl", "root/SliderRoot", "thumb/SliderThumb", "track/SliderTrack", "indicator/SliderIndicator"]
      .map(part => "reference/node_modules/@base-ui/react/slider/" + part + ".mjs"),
  ]
  const sources = Object.fromEntries(await Promise.all(paths.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/slider-direction-browser.json"), JSON.stringify({
    browser: await browser.version(), sources, reports,
  }, null, 2) + "\n")
  console.log(reports.length + " Slider direction scenes / " + reports.reduce((n, report) => n + report.phases.length, 0) + " states")
} finally {
  await browser?.close()
  await server.close()
}
