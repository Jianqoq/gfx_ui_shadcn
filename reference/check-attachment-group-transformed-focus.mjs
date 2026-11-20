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
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-group-focus-transform"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4259, strictPort: true },
})
await server.listen()
let browser
try {
  browser = await chromium.launch({
    executablePath: "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ reducedMotion: "reduce" })
  const measure = async (group) => {
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
    const button = group.querySelector("button")
    const target = button.getBoundingClientRect()
    const viewport = group.getBoundingClientRect()
    return {
      scroll: group.scrollLeft,
      maximum: group.scrollWidth - group.clientWidth,
      bounds: [target.left - viewport.left, target.right - viewport.left],
      focused: document.activeElement === button,
    }
  }
  for (const direction of ["ltr", "rtl"]) {
    for (const transform of ["none", "translate", "compound", "area", "overflow"]) {
      await page.goto("http://127.0.0.1:4259/" + entry)
      const group = page.getByTestId("group")
      await group.evaluate((group, { direction, transform }) => {
        group.dir = direction
        group.style.width = "220px"
        const rtl = direction === "rtl"
        const before = document.createElement("button")
        before.textContent = "Focus before the group"
        group.before(before)
        const items = Array.from({ length: 3 }, () => {
          const item = document.createElement("section")
          item.dataset.slot = "attachment"
          item.style.cssText = "width:200px;height:42px;position:relative"
          return item
        })
        group.replaceChildren(...items)
        const button = document.createElement("button")
        button.textContent = "Open attachment"
        button.style.cssText = "width:40px;height:24px;position:absolute;inset-inline-start:20px;top:6px"
        const by = rtl ? -230 : 230
        const origin = transform === "none" ? items[1] : items[0]
        if (transform === "translate") button.style.transform = "translateX(" + by + "px)"
        if (transform === "compound") button.style.transform = "translateX(" + by + "px) scaleX(1.5)"
        if (transform === "area") origin.style.transform = "translateX(" + by + "px)"
        if (transform === "overflow") items[2].style.transform = "translateX(" + (rtl ? -120 : 120) + "px)"
        origin.append(button)
      }, { direction, transform })
      await page.getByRole("button", { name: "Focus before the group" }).focus()
      const before = await group.evaluate(measure)
      await page.keyboard.press("Tab")
      const after = await group.evaluate(measure)
      assert.equal(after.focused, true)
      const expectedBounds = {
        ltr: { none: [24, 64], translate: [42, 82], compound: [32, 92], area: [42, 82], overflow: [20, 60] },
        rtl: { none: [156, 196], translate: [138, 178], compound: [128, 188], area: [138, 178], overflow: [160, 200] },
      }
      assert.equal(after.maximum, transform === "overflow" ? 524 : 404)
      assert.equal(Math.abs(before.scroll), transform === "area" ? 208 : 0)
      assert.equal(Math.abs(after.scroll), transform === "overflow" ? 0 : 208)
      assert.deepEqual(after.bounds, expectedBounds[direction][transform])
      console.log(direction, transform, "focus placement and transformed scroll bounds verified")
    }
  }
} finally {
  await browser?.close()
  await server.close()
}
