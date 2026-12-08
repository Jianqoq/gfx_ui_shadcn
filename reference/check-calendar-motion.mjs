import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const port = 4395
const entry = path.join(root, "calendar-deps/node_modules/react-day-picker/dist/esm/index.js")
const server = await createServer({
  root,
  configLoader: "runner",
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-calendar-motion"),
  resolve: { alias: { "react-day-picker": entry } },
  optimizeDeps: { entries: ["calendar-motion.html"], include: ["react", "react-dom/client", "react-day-picker"] },
  server: { port, strictPort: true },
})
const midpoint = 0.775561
function near(actual, expected) {
  assert.ok(Math.abs(actual - expected) < 0.0005, `${actual} differs from ${expected}`)
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({ headless: true, channel: "chrome" })
  const page = await browser.newPage({ viewport: { width: 880, height: 640 }, timezoneId: "UTC" })
  for (const dir of ["ltr", "rtl"]) for (const move of ["Previous", "Next"]) {
    await page.goto(`http://127.0.0.1:${port}/calendar-motion.html?dir=${dir}`)
    await page.getByRole("button", { name: `Go to the ${move} Month` }).click()
    const months = dir === "rtl" ? 2 : 1
    await page.waitForFunction(count =>
      document.getAnimations().filter(animation => animation.animationName?.startsWith("rdp-")).length === count,
    months * 4)
    const report = await page.evaluate(() => {
      const root = document.querySelector('[data-testid="calendar"]')
      const animations = root.getAnimations({ subtree: true }).filter(animation =>
        animation.animationName?.startsWith("rdp-"),
      )
      for (const animation of animations) {
        animation.pause()
        animation.currentTime = 150
      }
      return {
        hiddenMonths: root.querySelectorAll(".rdp-month[aria-hidden=true]").length,
        tracks: animations.map(animation => {
          const element = animation.effect.target
          const style = getComputedStyle(element)
          const matrix = new DOMMatrixReadOnly(style.transform)
          return {
            hidden: element.closest('[aria-hidden="true"]') !== null,
            duration: animation.effect.getTiming().duration,
            easing: style.animationTimingFunction,
            opacity: Number(style.opacity),
            widthRatio: matrix.m41 / element.getBoundingClientRect().width,
            fade: animation.animationName.startsWith("rdp-fade"),
          }
        }),
      }
    })
    const direction = (move === "Next" ? 1 : -1) * (dir === "rtl" ? -1 : 1)
    assert.equal(report.hiddenMonths, months)
    assert.equal(report.tracks.length, months * 4)
    for (const track of report.tracks) {
      assert.equal(track.duration, 300)
      assert.equal(track.easing, "cubic-bezier(0.4, 0, 0.2, 1)")
      if (track.fade) {
        near(track.opacity, track.hidden ? 1 - midpoint : midpoint)
      } else {
        near(track.widthRatio, direction * (track.hidden ? -midpoint : 1 - midpoint))
      }
    }
  }
  await page.goto(`http://127.0.0.1:${port}/calendar-motion.html`)
  await page.getByRole("button", { name: "Today, Wednesday, October 15th, 2025" }).focus()
  await page.keyboard.press("PageDown")
  await page.getByRole("grid", { name: "November 2025" }).waitFor()
  assert.equal(await page.evaluate(() => document.getAnimations().filter(animation =>
    animation.animationName?.startsWith("rdp-"),
  ).length), 0)
  console.log("Calendar Motion source: four directional transitions, each sampled at 150 ms.")
} finally {
  await browser?.close()
  await server.close()
}
