import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const output = path.resolve(root, "../artifacts")
const server = await createServer({
  root, configLoader: "native", cacheDir: path.join(output, "menu-scrollbar-vite"),
  optimizeDeps: { entries: ["menu-scrollbar.tsx"] },
  server: { host: "127.0.0.1", port: 4235, strictPort: true },
})
const selection = process.argv.slice(2)
let browser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    // Headless Chromium does not reserve the desktop scrollbar gutter.
    headless: false,
  })
  const page = await browser.newPage({ viewport: { width: 460, height: 290 }, deviceScaleFactor: 1 })
  const cases = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const dir of ["ltr", "rtl"]) for (const length of ["short", "long"]) {
      const name = `${style}-${mode}-${dir}-${length}`
      if (selection.length && !selection.includes(name)) continue
      await page.goto("http://127.0.0.1:4235/menu-scrollbar.html?" + new URLSearchParams({ style, mode, dir, length }))
      await page.evaluate(() => document.fonts.ready)
      await page.getByTestId("trigger").click()
      const popup = page.getByTestId("menu")
      await popup.waitFor()
      const read = (phase, row) => popup.evaluate((popup, { phase, row }) => {
        const bounds = (node) => {
          const { x, y, width, height } = node.getBoundingClientRect()
          return [x, y, width, height]
        }
        return { phase, popup: bounds(popup), row: bounds(popup.querySelector(`[data-testid="${row}"]`)),
          focus: document.activeElement?.dataset.testid ?? null,
          gutter: popup.offsetWidth - popup.clientWidth, scroll: popup.scrollTop }
      }, { phase, row })
      const open = await read("open", "row-0")
      await page.mouse.move(240, 26)
      await page.screenshot({ path: path.join(output, `browser-menu-scrollbar-${name}.png`) })
      const states = [open]
      if (length === "long") {
        const [x, y, width] = open.popup
        const railX = dir === "rtl" ? x + 7 : x + width - 7
        await page.mouse.move(railX, y + 32)
        await page.mouse.down()
        await page.mouse.move(railX, y + 72, { steps: 2 })
        await page.mouse.up()
        states.push(await read("drag", "row-5"))
      }
      await page.keyboard.press("End")
      states.push(await read("end", length === "short" ? "row-3" : "row-23"))
      await page.keyboard.press("Home")
      states.push(await read("home", "row-0"))
      cases.push({ name, states })
    }
  }
  await fs.writeFile(path.join(output, "browser-menu-scrollbar.json"),
    JSON.stringify({ browser: browser.version(), cases }, null, 2) + "\n")
  console.log(`${cases.length} visible Chromium menu scrollbar cases captured`)
} finally {
  await browser?.close()
  await server.close()
}
