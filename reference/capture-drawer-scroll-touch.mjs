import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.resolve(root, "../artifacts")
const cases = JSON.parse(await fs.readFile(path.join(root, "../tests/fixtures/drawer-scroll-touch-cases.json")))
const server = await createServer({
  root, configLoader: "native", cacheDir: path.join(artifacts, "drawer-scroll-touch-vite-cache"),
  optimizeDeps: { entries: ["drawer-scroll-touch.tsx"] },
  server: { host: "127.0.0.1", port: 4234, strictPort: true },
})
const selection = process.argv.slice(2)
let browser
try {
  await fs.mkdir(artifacts, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true })
  const reports = []
  for (const scenario of cases) {
    if (selection.length && !selection.includes(scenario.id)) continue
    const page = await browser.newPage({ viewport: { width: 740, height: 620 }, hasTouch: true, reducedMotion: "reduce" })
    try {
      await page.goto(`http://127.0.0.1:4234/drawer-scroll-touch.html?case=${scenario.id}`)
      await page.getByTestId("trigger").tap()
      await page.getByTestId("setup").click()
      const viewport = page.locator('[data-slot="scroll-area-viewport"]')
      const start = await viewport.boundingBox()
      const read = () => viewport.evaluate((node, rtl) => {
        const bounds = document.querySelector('[data-testid="popup"]').getBoundingClientRect()
        return { scroll: [(rtl ? -1 : 1) * node.scrollLeft, node.scrollTop], popup: [bounds.x, bounds.y] }
      }, Boolean(scenario.rtl))
      const before = await read()
      if (JSON.stringify(before.scroll) !== JSON.stringify(scenario.offset)) throw Error(`Unexpected initial scroll position for ${scenario.id}: ${before.scroll}`)
      const cdp = await page.context().newCDPSession(page)
      const x = start.x + 150, y = start.y + 115
      await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] })
      let held
      try {
        for (let step = 1; step <= 12; step++) {
          await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: x + scenario.delta[0] * step / 12, y: y + scenario.delta[1] * step / 12 }] })
          await page.waitForTimeout(20)
        }
        await page.waitForTimeout(145)
        held = await read()
      } finally {
        await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] })
      }
      reports.push({ id: scenario.id, before, held, open: await page.getByTestId("popup").isVisible() })
    } finally {
      await page.close()
    }
  }
  await fs.writeFile(path.join(artifacts, "browser-drawer-scroll-touch.json"), JSON.stringify({ browser: browser.version(), cases: reports }, null, 2) + "\n")
  console.log(`${reports.length} Chromium Drawer scroll touch cases captured`)
} finally {
  await browser?.close()
  await server.close()
}
