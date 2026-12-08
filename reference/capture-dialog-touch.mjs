import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const port = 4203
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"), configLoader: "native",
  cacheDir: path.join(artifacts, "dialog-touch-vite-cache"),
  optimizeDeps: { entries: ["dialogs.tsx"] },
  server: { port, strictPort: true },
})
let browser

async function measure(style, mode, kind, device) {
  const page = await browser.newPage({ viewport: { width: 960, height: 720 }, hasTouch: device === "touch" })
  const at = id => page.getByTestId(id)
  const focusIs = id => page.waitForFunction(expected => document.activeElement?.dataset.testid === expected, id)
  const press = target => device === "touch" ? target.tap() : target.click()
  const states = []
  try {
    await page.goto(`http://127.0.0.1:${port}/?scene=dialogs&style=${style}&mode=${mode}&kind=${kind}`)
    await at("trigger").waitFor()
    await page.evaluate(() => document.fonts.ready)
    await press(at("trigger"))
    await page.getByRole("dialog", { name: "Edit profile" }).waitFor()
    const entry = kind === "initial-target" ? "save" : device === "touch" ? "content" : "name"
    await focusIs(entry)
    states.push({ operation: "open", focus: entry })
    if (kind === "modal") {
      if (device === "touch") {
        await page.keyboard.press("Tab")
        await focusIs("name")
        states.push({ operation: "tab", focus: "name" })
      }
      await press(at("nested-trigger"))
      await at("nested-content").waitFor()
      const nested = device === "touch" ? "nested-content" : "nested-close"
      await focusIs(nested)
      states.push({ operation: "nested", focus: nested })
      await page.keyboard.press("Escape")
      await at("nested-content").waitFor({ state: "hidden" })
      await focusIs("nested-trigger")
      states.push({ operation: "escape-nested", focus: "nested-trigger" })
    }
    await page.keyboard.press("Escape")
    await at("content").waitFor({ state: "hidden" })
    await focusIs("trigger")
    states.push({ operation: "escape", focus: "trigger" })
    await page.keyboard.press("Enter")
    await at("content").waitFor({ state: "visible" })
    const reentry = kind === "initial-target" ? "save" : "name"
    await focusIs(reentry)
    states.push({ operation: "reopen", focus: reentry })
    await page.keyboard.press("Escape")
    await at("content").waitFor({ state: "hidden" })
    await focusIs("trigger")
    states.push({ operation: "escape-after-reopen", focus: "trigger" })
    assert.deepEqual(await stateEvents(page), [true, false, true, false])
    return { style, mode, kind, device, states }
  } finally {
    await page.close()
  }
}

async function stateEvents(page) {
  const value = JSON.parse(await page.getByTestId("state").textContent())
  return value.events.map(event => event.open)
}

try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const cases = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      for (const kind of ["modal", "initial-target"]) {
        for (const device of ["touch", "mouse"]) cases.push(await measure(style, mode, kind, device))
      }
    }
  }
  await fs.mkdir(artifacts, { recursive: true })
  await fs.writeFile(path.join(artifacts, "browser-dialog-touch.json"), JSON.stringify({ browser: browser.version(), cases }, null, 2) + "\n")
  console.log(`${cases.length} Chromium Dialog focus profiles`)
} finally {
  await browser?.close()
  await server.close()
}
