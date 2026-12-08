import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const port = 4231
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"), configLoader: "native",
  cacheDir: path.join(artifacts, "hover-card-touch-vite-cache"),
  optimizeDeps: { entries: ["hover-cards.tsx"] },
  server: { port, strictPort: true },
})
let browser

async function measure(style, mode) {
  const page = await browser.newPage({ viewport: { width: 960, height: 720 }, hasTouch: true })
  const cdp = await page.context().newCDPSession(page)
  const at = id => page.getByTestId(id)
  const read = () => page.evaluate(() => ({
    open: Boolean(document.querySelector('[data-testid="content"]:not([data-closed])')),
    events: window.hoverCardState.events,
    navigations: window.hoverCardState.navigations,
  }))
  const closed = async operation => {
    const { open, events } = await read()
    assert.equal(open, false, operation)
    assert.deepEqual(events, [], operation)
    return { operation, open, events }
  }
  const states = []
  try {
    await page.goto(`http://127.0.0.1:${port}/?scene=hover-cards&style=${style}&mode=${mode}`)
    await page.waitForFunction(() => Boolean(window.hoverCardState))
    await at("trigger").tap()
    await page.waitForTimeout(760)
    const tap = await closed("tap")
    const { navigations } = await read()
    assert.equal(navigations, 1)
    states.push({ ...tap, navigations })

    const bounds = await at("second").boundingBox()
    assert(bounds)
    await cdp.send("Input.dispatchTouchEvent", {
      type: "touchStart",
      touchPoints: [{ x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 }],
    })
    try {
      await page.waitForTimeout(890)
      states.push(await closed("held"))
    } finally {
      await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] })
    }
    await page.waitForTimeout(760)
    states.push(await closed("released"))
    await at("outside").focus()
    await page.keyboard.press("Shift+Tab")
    await page.waitForFunction(() => document.activeElement?.dataset?.testid === "second")
    await at("content").waitFor({ state: "visible" })
    const { open, events } = await read()
    assert(open && events.at(-1)?.reason === "trigger-focus")
    states.push({ operation: "keyboard", open, events })

    await page.reload()
    await page.waitForFunction(() => Boolean(window.hoverCardState))
    await at("trigger").tap()
    await page.waitForTimeout(760)
    await closed("second-tap")
    const trigger = await at("trigger").boundingBox()
    assert(trigger)
    await page.mouse.move(trigger.x + trigger.width / 2 + 2, trigger.y + trigger.height / 2)
    await page.waitForTimeout(760)
    await closed("mouse-without-reentry")
    const outside = await at("outside").boundingBox()
    assert(outside)
    await page.mouse.move(outside.x + outside.width / 2, outside.y + outside.height / 2)
    await page.mouse.move(trigger.x + trigger.width / 2 + 2, trigger.y + trigger.height / 2)
    await at("content").waitFor({ state: "visible" })
    const mouse = await read()
    assert.deepEqual(mouse.events, [{ open: true, reason: "trigger-hover" }])
    states.push({ operation: "mouse-reentry", open: mouse.open, events: mouse.events })
    return { style, mode, states }
  } finally {
    await page.close()
  }
}

try {
  await fs.mkdir(artifacts, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    try {
      profiles.push(await measure(style, mode))
    } catch (error) {
      throw new Error(`Chromium Hover Card touch profile failed: ${style}-${mode}`, { cause: error })
    }
  }
  const report = { chromium: browser.version(), profiles }
  await fs.writeFile(path.join(artifacts, "browser-hover-card-touch.json"), JSON.stringify(report, null, 2) + "\n")
  console.log(`${profiles.length} Chromium Hover Card touch profiles verified`)
} finally {
  await browser?.close()
  await server.close()
}
