import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "attachment.html"
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-snap"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4238, strictPort: true },
})
await server.listen()

let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 900, height: 900 }, reducedMotion: "reduce" })
  for (const style of ["nova", "vega"]) {
    await page.goto("http://127.0.0.1:4238/" + entry + "?style=" + style)
    const source = page.getByTestId("group")
    await source.waitFor()
    const report = await source.evaluate(original => {
      const defaultItem = original.firstElementChild
      const group = (width, entries, direction = "ltr") => {
        const scroller = original.cloneNode(false)
        scroller.removeAttribute("data-testid")
        scroller.style.width = width + "px"
        scroller.dir = direction
        const items = entries.map(({ width, slot = "attachment", hidden = false }) => {
          const item = defaultItem.cloneNode(false)
          if (slot === null) item.removeAttribute("data-slot")
          else item.setAttribute("data-slot", slot)
          Object.assign(item.style, { width: width + "px", maxWidth: "none", minWidth: "0px", height: "40px" })
          if (hidden) item.style.display = "none"
          scroller.append(item)
          return item
        })
        original.after(scroller)
        return { scroller, items }
      }
      const measure = (scroller, targets) => targets.map(target => {
        scroller.scrollTo({ left: target, behavior: "instant" })
        return scroller.scrollLeft
      })
      const widths = (...values) => values.map(width => ({ width }))
      const targets = [0, 34, 105, 106, 107, 150, 211, 300, 309, 400, 999]
      const standard = group(220, widths(200, 200, 200))
      const computed = getComputedStyle(standard.scroller)
      const rules = [computed.scrollSnapType, computed.overscrollBehaviorX,
        getComputedStyle(standard.items[1]).scrollSnapAlign]
      const nearest = measure(standard.scroller, targets)
      standard.scroller.scrollTo({ left: 150, behavior: "instant" })
      standard.items[0].style.width = "170px"
      const retainedAfterItemResize = standard.scroller.scrollLeft
      standard.scroller.style.width = "490px"
      const retainedAtEdge = standard.scroller.scrollLeft
      standard.scroller.style.width = "220px"
      const retainedAfterViewportRestored = standard.scroller.scrollLeft
      standard.items[1].remove()
      const removed = standard.scroller.scrollLeft
      standard.scroller.remove()
      const mixed = group(220, [
        { width: 70, slot: "other" },
        { width: 200 },
        { width: 200, hidden: true },
        { width: 200 },
      ])
      const mixedRule = getComputedStyle(mixed.items[0]).scrollSnapAlign
      const mixedTargets = measure(mixed.scroller, [0, 1, 60, 150, 275, 500])
      mixed.scroller.remove()
      const combined = group(220, [
        { width: 70, slot: "other" },
        { width: 200 },
        { width: 200, hidden: true },
        { width: 360 },
        { width: 150 },
      ])
      const combinedTargets = measure(combined.scroller, [0, 150, 275, 377, 462, 999])
      combined.scroller.remove()
      const oversized = group(220, widths(120, 360, 150))
      const oversizedTargets = measure(oversized.scroller, [0, 65, 130, 139, 180, 235, 267, 272, 276, 320, 450])
      oversized.scroller.remove()
      const rtl = group(220, widths(200, 200, 200), "rtl")
      const rtlTargets = measure(rtl.scroller, targets.map(value => -value))
      rtl.scroller.remove()
      return {
        rules, nearest, retainedAfterItemResize, retainedAtEdge, retainedAfterViewportRestored,
        removed, mixedRule, mixedTargets, combinedTargets, oversizedTargets, rtlTargets,
      }
    })
    assert.deepEqual(report, {
      rules: ["x mandatory", "contain", "start"],
      nearest: [0, 0, 208, 208, 208, 208, 208, 208, 404, 404, 404],
      retainedAfterItemResize: 178,
      retainedAtEdge: 104,
      retainedAfterViewportRestored: 178,
      removed: 162,
      mixedRule: "none",
      mixedTargets: [78, 78, 78, 78, 274, 274],
      combinedTargets: [78, 78, 290, 377, 438, 596],
      oversizedTargets: [0, 128, 130, 139, 180, 235, 267, 272, 276, 276, 434],
      rtlTargets: [0, 0, -208, -208, -208, -208, -208, -208, -404, -404, -404],
    })
    const target = await source.evaluate(original => {
      const scroller = original.cloneNode(true)
      scroller.id = "snap-input"
      Object.assign(scroller.style, {
        position: "fixed", top: "24px", left: "24px", width: "340px", zIndex: 999,
      })
      original.after(scroller)
      const box = scroller.getBoundingClientRect()
      return { x: box.x + 40, y: box.y + box.height / 2 }
    })
    await page.mouse.move(target.x, target.y)
    const wheel = []
    for (const delta of [40, 40, 40, -40, -40, -40, 230, 800, -20]) {
      await page.mouse.wheel(delta, 0)
      await page.waitForTimeout(375)
      wheel.push(await page.locator("#snap-input").evaluate(scroller => scroller.scrollLeft))
    }
    assert.deepEqual(wheel, [0, 0, 0, 0, 0, 0, 272, 476, 476])
    console.log(style, JSON.stringify({ ...report, wheel }))
  }
} finally {
  await browser?.close()
  await server.close()
}
