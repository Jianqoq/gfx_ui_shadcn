import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-disclosure"),
  optimizeDeps: { entries: [path.join(root, "combobox-validation.html")] },
  server: { port: 4363, strictPort: true, hmr: { overlay: false } },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 480, height: 420 } })
  const results = {}
  for (const kind of ["external", "portal-open"]) {
    await page.goto("http://127.0.0.1:4363/combobox-validation.html?kind=" + kind)
    const marker = page.getByTestId("sentinel")
    await marker.focus()
    const editor = page.getByTestId("editor")
    const disclosure = page.locator('[data-slot="input-group-button"]')
    const popup = page.locator('[data-slot="combobox-content"]')
    const record = async action => {
      results[kind].push(await page.evaluate(async action => {
        for (let frame = 0; frame < 3; frame++) await new Promise(requestAnimationFrame)
        const button = document.querySelector('[data-slot="input-group-button"]')
        const focus = document.activeElement?.getAttribute("data-testid")
          ?? document.activeElement?.getAttribute("data-slot")
        const controls = document.getElementById(button?.getAttribute("aria-controls") ?? "")
        return {
          action, focus,
          button: button ? {
            role: button.getAttribute("role") ?? "button",
            popup: button.getAttribute("aria-haspopup"),
            expanded: button.getAttribute("aria-expanded") === "true",
            controls: controls?.getAttribute("data-slot") ?? controls?.getAttribute("role") ?? null,
            required: button.getAttribute("aria-required"),
            tabIndex: button.tabIndex,
          } : null,
        }
      }, action))
    }
    results[kind] = []
    if (kind === "external") {
      await record("initial")
      await page.keyboard.press("Tab")
      await record("tab-to-editor")
      await page.keyboard.press("Tab")
      await record("tab-to-disclosure")
      await disclosure.hover()
      await page.mouse.down()
      await popup.waitFor()
      await record("disclosure-down-opens")
      await page.mouse.up()
      await record("disclosure-up-stays-open")
      await disclosure.hover()
      await page.mouse.down()
      await record("disclosure-down-closes")
      await page.mouse.up()
      await record("disclosure-up-stays-closed")
      await page.keyboard.press("ArrowDown")
      await popup.waitFor()
      await record("arrow-opens-editor")
      await page.keyboard.press("Tab")
      await record("tab-to-open-disclosure")
    } else {
      await page.getByTestId("trigger").click()
      await editor.waitFor()
      await record("open")
      await page.keyboard.press("Tab")
      await record("tab-to-disclosure")
      await disclosure.press("ArrowDown")
      await record("arrow-refocuses-editor")
      await page.evaluate(() => window.comboboxValidationRun("report"))
      await record("invalid")
      await disclosure.press("Enter")
      await record("enter-on-disclosure")
    }
  }
  const file = path.join(root, "../tests/fixtures/combobox-disclosure-browser.json")
  const data = Object.keys(results).map(key =>
    "  " + JSON.stringify(key) + ": [\n" + results[key].map(s => "    " + JSON.stringify(s)).join(",\n") + "\n  ]"
  )
  if (process.argv.includes("--write")) await fs.writeFile(file, "{\n" + data.join(",\n") + "\n}\n")
  else assert.deepEqual(results, JSON.parse(await fs.readFile(file, "utf8")))
  console.log("Official Combobox disclosure: 14 semantic and keyboard states")
} finally {
  await browser?.close()
  await server.close()
}
