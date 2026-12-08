import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const port = 4228
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"), configLoader: "native",
  cacheDir: path.join(artifacts, "drawer-touch-vite-cache"),
  optimizeDeps: { entries: ["drawer.tsx"] },
  server: { port, strictPort: true },
})
const sizes = { down: [720, 620], up: [430, 620], left: [600, 560], right: [880, 620], snap: [720, 620], nested: [880, 620] }
let browser

async function swipe(page, cdp, popup, direction, amount) {
  const handle = popup.locator(':scope > [data-slot="drawer-swipe-handle"]')
  const bounds = await handle.boundingBox()
  assert(bounds, "Drawer swipe handle is missing")
  const x = bounds.x + bounds.width / 2
  const y = bounds.y + bounds.height / 2
  const dx = direction === "left" ? -amount : direction === "right" ? amount : 0
  const dy = direction === "up" ? -amount : direction === "down" ? amount : 0
  // Chromium filters the first few moves. Base starts measuring at the first
  // delivered touchmove, so compare the drag with the DOM event coordinates.
  await page.evaluate(() => {
    window.drawerFirstMove = null
    document.addEventListener("touchmove", event => {
      const { clientX, clientY } = event.touches[0]
      window.drawerFirstMove = [clientX, clientY]
    }, { capture: true, passive: true, once: true })
  })
  await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] })
  try {
    for (let step = 1; step <= 12; step++) {
      await cdp.send("Input.dispatchTouchEvent", {
        type: "touchMove", touchPoints: [{ x: x + dx * step / 12, y: y + dy * step / 12 }],
      })
    }
    await page.waitForTimeout(140)
    const during = await handle.boundingBox()
    const first = await page.evaluate(() => window.drawerFirstMove)
    assert(first, "Chromium delivered no touch movement")
    const travelled = dx ? during.x - bounds.x : during.y - bounds.y
    const expected = dx ? x + dx - first[0] : y + dy - first[1]
    assert(Math.abs(expected) > 5 && Math.abs(travelled - expected) < 2,
      `Drawer followed touch by ${travelled}px while held, expected ${expected}px`)
  } finally {
    await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] })
  }
}

async function measure(style, mode, scene) {
  const [width, height] = sizes[scene]
  const page = await browser.newPage({ viewport: { width, height }, hasTouch: true, reducedMotion: "reduce" })
  const cdp = await page.context().newCDPSession(page)
  const states = []
  const at = id => page.getByTestId(id)
  const popup = at("popup")
  const focusIs = async (id, operation) => {
    await page.waitForFunction(expected => document.activeElement?.dataset.testid === expected, id)
    states.push({ operation, focus: id })
  }
  try {
    await page.goto(`http://127.0.0.1:${port}/drawer.html?style=${style}&mode=${mode}&scene=${scene}`)
    await at("trigger").tap()
    await popup.waitFor()
    await focusIs("popup", "open")
    if (scene === "snap") {
      await swipe(page, cdp, popup, "down", -175)
      const snapped = async (stop, top) => {
        await page.waitForFunction(([stop, top]) =>
          JSON.parse(document.querySelector('[data-testid="values"]').textContent).snap === stop
          && Math.abs(document.querySelector('[data-testid="popup"]').getBoundingClientRect().top - top) < 0.1,
        [stop, top])
      }
      await snapped(0.56, height * 0.44)
      states.push({ operation: "snap", selected: 0.56 })
      await swipe(page, cdp, popup, "down", -138)
      await snapped(1, 96)
      states.push({ operation: "snap-full", selected: 1 })
    } else if (scene === "nested") {
      await at("nested-trigger").tap()
      const nested = at("nested-popup")
      await nested.waitFor()
      await focusIs("nested-popup", "nested")
      await swipe(page, cdp, nested, "down", 228)
      await nested.waitFor({ state: "hidden" })
      await focusIs("nested-trigger", "nested-dismiss")
    } else {
      const base = await popup.boundingBox()
      await swipe(page, cdp, popup, scene, 48)
      const settled = await popup.boundingBox()
      assert.deepEqual(settled, base)
      states.push({ operation: "rebound", open: true })
      await swipe(page, cdp, popup, scene, scene === "left" ? 276 : scene === "right" ? 246 : 162)
      await popup.waitFor({ state: "hidden" })
      await focusIs("trigger", "dismiss")
      await at("trigger").tap()
      await popup.waitFor()
    }
    await at("close").tap()
    await popup.waitFor({ state: "hidden" })
    await focusIs("trigger", "tap-close")
    return { profile: `${style}-${mode}-${scene}`, states }
  } finally {
    await page.close()
  }
}

try {
  await fs.mkdir(artifacts, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true })
  const profiles = []
  const selection = process.argv.slice(2)
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const scene of Object.keys(sizes)) {
    const profile = `${style}-${mode}-${scene}`
    if (selection.length && !selection.includes(profile)) continue
    try {
      profiles.push(await measure(style, mode, scene))
    } catch (error) {
      throw new Error(`Chromium Drawer touch profile failed: ${profile}`, { cause: error })
    }
  }
  await fs.writeFile(path.join(artifacts, "browser-drawer-touch.json"), JSON.stringify(profiles, null, 2) + "\n")
  console.log(`${profiles.length} Chromium Drawer touch profiles verified`)
} finally {
  await browser?.close()
  await server.close()
}
