import assert from "node:assert/strict"
import { mkdir, readFile, writeFile } from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "select-direction.html"
const fixture = path.resolve(root, "../tests/fixtures/select-direction-browser.json")
const screenshots = path.resolve(root, "../artifacts/select-direction")
const cases = [
  { trigger: "ltr", popup: "ltr", behavior: "ltr" },
  { trigger: "ltr", popup: "ltr", behavior: "rtl" },
  { trigger: "rtl", popup: "ltr", behavior: "rtl" },
  { trigger: "ltr", popup: "rtl", behavior: "rtl" },
  { trigger: "rtl", popup: "rtl", behavior: "ltr" },
  { trigger: "rtl", popup: "rtl", behavior: "rtl" },
  { trigger: "ltr", popup: "ltr", behavior: "ltr", logical: true },
  { trigger: "ltr", popup: "ltr", behavior: "rtl", logical: true },
]
const server = await createServer({
  root,
  configLoader: "runner",
  cacheDir: path.resolve(root, "../artifacts/.vite-select-direction"),
  optimizeDeps: { entries: [entry], include: ["@base-ui/react/select", "@base-ui/react/direction-provider"] },
  server: { host: "127.0.0.1", port: 0, watch: null, ws: false },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const capture = process.argv.includes("--screenshots")
  if (capture) await mkdir(screenshots, { recursive: true })
  const states = []
  for (const style of ["nova", "vega"]) {
    for (const [index, profile] of cases.entries()) {
      const page = await browser.newPage({ viewport: { width: 520, height: 400 }, reducedMotion: "reduce" })
      try {
        const query = new URLSearchParams({ style, ...profile })
        await page.goto(new URL(entry + "?" + query, server.resolvedUrls.local[0]).href)
        const trigger = page.getByTestId("direction-trigger")
        await trigger.waitFor()
        await page.evaluate(() => document.fonts.ready)
        await trigger.press("ArrowDown")
        const popup = page.getByTestId("direction-popup")
        await popup.waitFor()
        const geometry = await page.evaluate(() => {
          const part = id => document.querySelector('[data-testid="direction-' + id + '"]')
          const trigger = part("trigger")
          const popup = part("popup")
          const row = part("apple")
          const rect = element => element.getBoundingClientRect()
          const indicator = row.querySelector("svg")
          const textEdge = element => {
            const range = document.createRange()
            range.selectNodeContents(element)
            const text = rect(range)
            const bounds = rect(element)
            return text.left - bounds.left < bounds.right - text.right ? "left" : "right"
          }
          return {
            triggerDirection: getComputedStyle(trigger).direction,
            popupDirection: getComputedStyle(popup).direction,
            triggerX: Math.round(rect(trigger).left),
            chevronX: Math.round(rect(trigger.querySelector("svg")).left - rect(trigger).left),
            popupX: Math.round(rect(popup.parentElement).left),
            popupWidth: Math.round(rect(popup.parentElement).width),
            indicatorRight: Math.round(rect(row).right - rect(indicator).right),
            valueTextEdge: textEdge(part("value")),
            side: popup.getAttribute("data-side"),
            align: popup.getAttribute("data-align"),
          }
        })
        if (capture) {
          await popup.evaluate(async element => {
            await Promise.allSettled(element.getAnimations().map(animation => animation.finished))
          })
          await page.screenshot({ path: path.join(screenshots, `browser-${style}-${index}.png`) })
        }
        await page.keyboard.press("ArrowDown")
        await page.keyboard.press("Enter")
        assert.equal(await trigger.getAttribute("aria-expanded"), "false")
        assert.equal(await page.getByTestId("direction-value").textContent(), "Banana")
        states.push({ style, ...profile, ...geometry })
      } finally {
        await page.close()
      }
    }
  }
  if (process.argv.includes("--write")) {
    await writeFile(fixture, JSON.stringify(states, null, 2) + "\n")
  } else {
    assert.deepEqual(states, JSON.parse(await readFile(fixture, "utf8")))
  }
  console.log("Checked " + states.length + " Select direction profiles in Chromium " + browser.version())
} finally {
  await browser?.close()
  await server.close()
}
