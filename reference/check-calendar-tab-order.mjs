import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const port = 4394
const entry = path.join(root, "calendar-deps/node_modules/react-day-picker/dist/esm/index.js")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  configLoader: "runner",
  cacheDir: path.resolve(root, "../artifacts/.vite-calendar-tab"),
  resolve: { alias: { "react-day-picker": entry } },
  optimizeDeps: { entries: ["calendar.html"], include: ["react", "react-dom/client", "react-day-picker"] },
  server: { port, strictPort: true },
})
const single = [
  "month-0.month-dropdown", "month-0.year-dropdown", "previous", "next", "month-0.day-2025-10-15",
]
const double = [
  "month-0.month-dropdown", "month-0.year-dropdown", "month-0.day-2025-10-15",
  "month-1.month-dropdown", "month-1.year-dropdown", "previous", "next",
]

async function activeId(page) {
  return page.evaluate(() => {
    const calendar = document.querySelector('[data-testid="calendar"]')
    const element = document.activeElement
    if (!calendar.contains(element)) return null
    const month = [...calendar.querySelectorAll(".rdp-month")].indexOf(element.closest(".rdp-month"))
    const label = element.getAttribute("aria-label")
    if (label === "Choose the Month") return `month-${month}.month-dropdown`
    if (label === "Choose the Year") return `month-${month}.year-dropdown`
    if (label === "Go to the Previous Month") return "previous"
    if (label === "Go to the Next Month") return "next"
    if (element.dataset.day === "10/15/2025") return `month-${month}.day-2025-10-15`
    return label
  })
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({ headless: true, channel: "chrome" })
  const page = await browser.newPage({ viewport: { width: 880, height: 640 }, timezoneId: "UTC" })
  for (const [months, dir, order] of [[1, "ltr", single], [2, "ltr", double], [2, "rtl", double]]) {
    const params = new URLSearchParams({ case: "dropdown", months, dir })
    await page.goto(`http://127.0.0.1:${port}/calendar.html?${params}`)
    await page.getByTestId("calendar").waitFor()
    for (const expected of order) {
      await page.keyboard.press("Tab")
      assert.equal(await activeId(page), expected, `${months} month(s), ${dir}: Tab`)
    }
    for (const expected of order.slice(0, -1).reverse()) {
      await page.keyboard.press("Shift+Tab")
      assert.equal(await activeId(page), expected, `${months} month(s), ${dir}: Shift+Tab`)
    }
    const navSpan = await page.getByTestId("calendar").locator("nav").evaluate(nav => {
      const row = nav.closest(".rdp-months")
      const { left, right, top } = nav.getBoundingClientRect()
      const bounds = row.getBoundingClientRect()
      return [left - bounds.left, right - bounds.right, top - bounds.top]
    })
    assert.deepEqual(navSpan, [0, 0, 0], "navigation spans the entire months row")
  }
  console.log("Calendar AfterCaption: forward and reverse Tab order for single month, two months and RTL.")
} finally {
  await browser?.close()
  await server.close()
}
