import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-popup-focus"),
  optimizeDeps: { entries: [path.join(root, "combobox-popup-focus.html")] },
  server: { port: 4372, strictPort: true, hmr: { overlay: false } },
})

async function capture(page, mode, opening, closing, external = false) {
  await page.goto(`http://127.0.0.1:4372/combobox-popup-focus.html?focus=${mode}${external ? "&external" : ""}`)
  await page.waitForFunction(() => typeof window.releasePopupFocus === "function")
  const snapshot = () => page.evaluate(async () => {
    await new Promise(requestAnimationFrame)
    await new Promise(requestAnimationFrame)
    return {
      focus: document.activeElement?.getAttribute("data-testid") ?? null,
      expanded: document.querySelector('[aria-expanded][data-testid]')?.getAttribute("aria-expanded") === "true",
      mounted: document.querySelector('[data-slot="combobox-content"]') !== null,
      events: [...window.popupFocusEvents],
    }
  })
  const trigger = page.getByTestId("trigger")
  if (external) await page.getByTestId("editor").fill("Ba")
  else if (opening === "keyboard") await trigger.press("ArrowDown")
  else if (opening === "activation") await trigger.press("Enter")
  else await trigger.click()
  await page.waitForFunction(() => window.popupFocusEvents.some(([event, open]) => event === "complete" && open))
  const opened = await snapshot()
  if (closing === "outside") await page.getByTestId("outside").click()
  else await page.keyboard.press("Escape")
  await page.waitForFunction(() => document.querySelector('[aria-expanded][data-testid]')?.getAttribute("aria-expanded") === "false")
  const held = await snapshot()
  await page.evaluate(() => window.releasePopupFocus())
  await page.locator('[data-slot="combobox-content"]').waitFor({ state: "detached" })
  return { mode, opening, closing, opened, held, released: await snapshot() }
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 960, height: 660 } })
  const cases = []
  const external = process.argv.includes("--external")
  const modes = ["default", "auto", "preserve", "ref", "ref-editor", "resolve", "resolve-default", "resolve-preserve"]
  const outsideModes = ["default", "auto", "ref", "resolve", "resolve-default", "resolve-preserve"]
  if (external) {
    for (const mode of modes) cases.push(await capture(page, mode, "type", "escape", true))
    for (const mode of outsideModes) cases.push(await capture(page, mode, "type", "outside", true))
  } else {
    for (const mode of modes) cases.push(await capture(page, mode, "keyboard", "escape"))
    for (const mode of outsideModes) cases.push(await capture(page, mode, "mouse", "outside"))
    cases.push(await capture(page, "resolve", "activation", "escape"))
  }
  const fixture = external ? "combobox-external-popup-focus-browser.json" : "combobox-popup-focus-browser.json"
  const file = path.join(root, "../tests/fixtures", fixture)
  if (process.argv.includes("--write")) await fs.writeFile(file, JSON.stringify(cases, null, 2) + "\n")
  else assert.deepEqual(cases, JSON.parse(await fs.readFile(file, "utf8")))
  console.log(`Official Combobox popup focus: ${cases.length} policies and input interactions`)
} finally {
  await browser?.close()
  await server.close()
}
