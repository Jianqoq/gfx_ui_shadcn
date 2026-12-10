import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root,
  configLoader: "native",
  cacheDir: path.resolve(root, "../artifacts/field-slots-vite"),
  optimizeDeps: { entries: ["field-slots.tsx"] },
  server: { host: "127.0.0.1", port: 4236, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: false,
  })
  const page = await browser.newPage({ viewport: { width: 460, height: 460 } })
  await page.goto("http://127.0.0.1:4236/field-slots.html")
  await page.waitForFunction(() => typeof window.setFieldSlotPhase === "function")
  const states = []
  for (const phase of [0, 1, 2]) {
    await page.evaluate((phase) => window.setFieldSlotPhase(phase), phase)
    await page.locator(`[data-phase="${phase}"]`).waitFor()
    await page.evaluate(async () => {
      await document.fonts.ready
      await new Promise((settled) => requestAnimationFrame(() => requestAnimationFrame(settled)))
    })
    states.push(await page.evaluate(() => {
      const part = (name) => document.querySelector(`[data-testid="${name}"]`)
      const field = part("field")
      const legend = part("legend")
      const separator = part("separator")
      const before = part("before").getBoundingClientRect()
      const after = part("after").getBoundingClientRect()
      const names = ["fieldset", "legend", "group", "field", "label",
        "title", "content", "description", "separator", "error"]
      const slots = Object.fromEntries(names.map((name) => [name, part(name)?.getAttribute("data-slot") ?? null]))
      slots.separatorContent = separator.lastElementChild?.getAttribute("data-slot") === "field-separator-content"
        ? "field-separator-content"
        : null
      return {
        slots,
        orientation: field.getAttribute("data-orientation"),
        invalid: field.getAttribute("data-invalid"),
        disabled: field.getAttribute("data-disabled"),
        legendVariant: legend?.getAttribute("data-variant") ?? null,
        separatorContent: separator.getAttribute("data-content"),
        gapWithoutError: part("error") ? null : after.top - before.bottom,
      }
    }))
  }

  const output = path.resolve(root, "../tests/fixtures/field-slots-browser.json")
  await fs.writeFile(output, JSON.stringify({ browser: browser.version(), states }, null, 2) + "\n")
  console.log(`Captured ${states.length} official Field source states`)
} finally {
  await browser?.close()
  await server.close()
}
