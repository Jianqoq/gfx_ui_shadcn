import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import "./generate.mjs"
import { chromium } from "playwright-core"
import { createServer } from "vite"

const root = import.meta.dirname
const artifacts = path.resolve(root, "../artifacts")
const paint = process.argv.includes("--paint")
const server = await createServer({
  root, configLoader: "native", cacheDir: path.join(artifacts, "drawer-stack-vite-cache"),
  optimizeDeps: { entries: ["drawer.tsx"] },
  server: { host: "127.0.0.1", port: 4199, strictPort: true },
})

async function pixels(page, points) {
  const screenshot = await page.screenshot()
  return page.evaluate(async ({ png, points }) => {
    const source = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob())
    const canvas = new OffscreenCanvas(source.width, source.height)
    const context = canvas.getContext("2d", { willReadFrequently: true })
    context.drawImage(source, 0, 0)
    source.close()
    return Object.fromEntries(Object.entries(points).map(([name, [x, y]]) => [
      name, Array.from(context.getImageData(Math.floor(x), Math.floor(y), 1, 1).data).slice(0, 3),
    ]))
  }, { png: screenshot.toString("base64"), points })
}

async function sample(page, popup) {
  const properties = await popup.evaluate((node, paint) => {
    const animations = node.getAnimations().filter(animation => animation instanceof CSSTransition)
    const front = paint ? document.querySelector('[data-testid="nested-popup"]')?.getAnimations() ?? [] : []
    window.drawerStackTransitions = [...animations, ...front]
    for (const animation of window.drawerStackTransitions) animation.pause()
    return animations.map(animation => {
      const { duration, easing } = animation.effect.getTiming()
      return { property: animation.transitionProperty, duration, easing }
    }).sort((a, b) => a.property.localeCompare(b.property))
  }, paint)
  assert.deepEqual(properties.map(({ property }) => property), ["filter", "height", "transform"])
  for (const property of properties) {
    assert.equal(property.easing, "cubic-bezier(0.22, 1, 0.36, 1)")
    assert.equal(property.duration, 450)
  }
  const frames = []
  for (const ms of [0, 45, 112.5, 225, 450]) {
    const frame = await popup.evaluate((node, ms) => {
      for (const animation of window.drawerStackTransitions) animation.currentTime = ms
      const css = getComputedStyle(node)
      const box = node.getBoundingClientRect()
      const matrix = new DOMMatrixReadOnly(css.transform)
      return { ms, height: parseFloat(css.height), y: box.y, paintHeight: box.height,
        scale: matrix.a, translateY: matrix.f, filter: css.filter }
    }, ms)
    if (paint) {
      const handle = await popup.locator(':scope > [data-slot="drawer-swipe-handle"]').evaluate(node => {
        const box = node.getBoundingClientRect()
        const height = parseFloat(getComputedStyle(node, "::after").height)
        return [box.x + box.width / 2, box.bottom - height * box.height / node.offsetHeight / 2]
      })
      frame.paint = await pixels(page, { rear: [120, frame.y + 6], handle })
    }
    frames.push(frame)
  }
  await page.evaluate(() => {
    for (const animation of window.drawerStackTransitions) animation.finish()
    delete window.drawerStackTransitions
  })
  return { properties, frames }
}

let browser
try {
  await fs.mkdir(artifacts, { recursive: true })
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const cases = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 880, height: 620 }, reducedMotion: "no-preference" })
    const query = new URLSearchParams({ style, mode, scene: "nested" })
    await page.goto(`http://127.0.0.1:4199/drawer.html?${query}`)
    await page.waitForFunction(() => typeof window.drawerVeto === "function")
    await page.evaluate(async () => {
      // The static geometry fixture suppresses transitions on purpose. Use the authored motion here.
      const suppression = [...document.querySelectorAll("style")].find(
        node => node.textContent.trim() === ":root * { transition-duration: 0s !important }",
      )
      if (!suppression) throw new Error("Expected the static Drawer fixture's transition suppression")
      suppression.remove()
      await document.fonts.ready
    })
    const popup = page.getByTestId("popup")
    if (paint) await page.addStyleTag({ content: `
      [data-testid="popup"] { background: #dc8c40 !important; }
      [data-testid="popup"] > [data-slot="drawer-swipe-handle"] {
        opacity: 1 !important;
        transition-property: none !important;
      }
      [data-testid="popup"] > [data-slot="drawer-swipe-handle"]::after { background: #3cdc78 !important; }
      [data-testid="nested-popup"] { background: #4678f5 !important; }
    ` })
    const waitForHeight = nested => page.waitForFunction(nested => {
      const node = document.querySelector('[data-testid="popup"]')
      return node?.hasAttribute("data-nested-drawer-open") === nested &&
        node.getAnimations().some(animation => animation.transitionProperty === "height")
    }, nested)
    await page.getByTestId("trigger").click()
    await popup.evaluate(async node => { await Promise.all(node.getAnimations().map(animation => animation.finished)) })
    await page.getByTestId("nested-trigger").click()
    await waitForHeight(true)
    const open = await sample(page, popup)
    await page.getByTestId("nested-popup").evaluate(async node => {
      await Promise.all(node.getAnimations().map(animation => animation.finished))
    })
    const frontPaint = paint ? (await pixels(page, { front: [660, 500] })).front : undefined
    await page.keyboard.press("Escape")
    await waitForHeight(false)
    const close = await sample(page, popup)
    cases.push({ style, mode, open, close, frontPaint })
    await page.close()
  }
  const report = { browser: browser.version(), cases }
  const file = path.join(artifacts, paint ? "browser-drawer-stack-paint.json" : "browser-drawer-stack-motion.json")
  await fs.writeFile(file, JSON.stringify(report, null, 2) + "\n")
  console.log(`Captured ${cases.length * 10} Drawer stack frames in Chromium ${report.browser}\n${file}`)
} finally {
  await browser?.close()
  await server.close()
}
