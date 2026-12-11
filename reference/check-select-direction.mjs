import assert from "node:assert/strict"
import { mkdir, readFile, writeFile } from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "select-direction.html"
const fixture = path.resolve(root, "../tests/fixtures/select-direction-browser.json")
const alignedFixture = path.resolve(root, "../tests/fixtures/select-aligned-direction-browser.json")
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
const alignedCases = [
  { trigger: "ltr", popup: "ltr", behavior: "ltr" },
  { trigger: "rtl", popup: "rtl", behavior: "rtl" },
  { trigger: "ltr", popup: "ltr", behavior: "ltr", long: true },
  { trigger: "ltr", popup: "ltr", behavior: "ltr", top: 8 },
]
const server = await createServer({
  root,
  configLoader: "runner",
  cacheDir: path.resolve(root, "../artifacts/.vite-select-direction"),
  optimizeDeps: { entries: [entry], include: ["@base-ui/react/select", "@base-ui/react/direction-provider"] },
  server: { host: "127.0.0.1", port: 0, watch: null, ws: false },
})

let browser

async function recordAligned(style, profile, captureIndex) {
  const page = await browser.newPage({ viewport: { width: 520, height: 400 }, reducedMotion: "reduce" })
  try {
    const query = new URLSearchParams({ style, aligned: "true", ...profile })
    await page.goto(new URL(entry + "?" + query, server.resolvedUrls.local[0]).href)
    const trigger = page.getByTestId("direction-trigger")
    await trigger.waitFor()
    await page.evaluate(() => document.fonts.ready)
    await trigger.press("ArrowDown")
    const popup = page.getByTestId("direction-popup")
    await popup.waitFor()
    const original = await popup.elementHandle()
    const checkpoints = []
    const inverse = profile.behavior === "ltr" ? "rtl" : "ltr"
    for (const behavior of [profile.behavior, inverse, profile.behavior]) {
      await page.evaluate(next => document.dispatchEvent(new CustomEvent("select-direction-change", { detail: next })), behavior)
      await page.waitForFunction(next => document.querySelector("[data-direction]").dataset.direction === next, behavior)
      const state = await popup.evaluate(async (element, originalElement) => {
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
        const { x, y, width, height } = element.getBoundingClientRect()
        const list = element.querySelector("[role=listbox]") ?? element
        return {
          samePopup: element === originalElement,
          x, y, width, height,
          scroll: list.scrollTop,
          side: element.getAttribute("data-side"),
          focus: document.activeElement?.dataset.testid ?? null,
        }
      }, original)
      assert.ok(state.samePopup, `${style}/${behavior} remounted an open Select`)
      assert.equal(await trigger.getAttribute("aria-expanded"), "true")
      if (captureIndex !== undefined) {
        await page.screenshot({ path: path.join(screenshots, `browser-${style}-aligned-${captureIndex}-${checkpoints.length}.png`) })
      }
      checkpoints.push({ behavior, ...state })
    }
    assert.equal(await page.getByTestId("direction-value").textContent(), profile.long ? "Option 15" : "Apple")
    return { style, ...profile, checkpoints }
  } finally {
    await page.close()
  }
}

try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const capture = process.argv.includes("--screenshots")
  if (capture) await mkdir(screenshots, { recursive: true })
  const states = []
  const alignedStates = []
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
    for (const [index, profile] of alignedCases.entries()) {
      alignedStates.push(await recordAligned(style, profile, capture ? index : undefined))
    }
  }
  if (process.argv.includes("--write")) {
    await writeFile(fixture, JSON.stringify(states, null, 2) + "\n")
    await writeFile(alignedFixture, JSON.stringify(alignedStates, null, 2) + "\n")
  } else {
    assert.deepEqual(states, JSON.parse(await readFile(fixture, "utf8")))
    assert.deepEqual(alignedStates, JSON.parse(await readFile(alignedFixture, "utf8")))
  }
  console.log(`Checked ${states.length} anchored and ${alignedStates.length} live aligned Select profiles in Chromium ${browser.version()}`)
} finally {
  await browser?.close()
  await server.close()
}
