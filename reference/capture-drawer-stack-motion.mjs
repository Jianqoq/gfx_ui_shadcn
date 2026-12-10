import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import "./generate.mjs"
import { chromium } from "playwright-core"
import { createServer } from "vite"

const root = import.meta.dirname
const artifacts = path.resolve(root, "../artifacts")
const server = await createServer({
  root, configLoader: "native", cacheDir: path.join(artifacts, "drawer-stack-vite-cache"),
  optimizeDeps: { entries: ["drawer.tsx"] },
  server: { host: "127.0.0.1", port: 4199, strictPort: true },
})

async function sample(popup) {
  const evidence = await popup.evaluate((node) => {
    const animations = node.getAnimations().filter(animation => animation instanceof CSSTransition)
    const properties = animations.map(animation => {
      const { duration, easing } = animation.effect.getTiming()
      return { property: animation.transitionProperty, duration, easing }
    }).sort((a, b) => a.property.localeCompare(b.property))
    for (const animation of animations) animation.pause()
    const frames = [0, 45, 112.5, 225, 450].map(ms => {
      for (const animation of animations) animation.currentTime = ms
      const css = getComputedStyle(node)
      const box = node.getBoundingClientRect()
      const matrix = new DOMMatrixReadOnly(css.transform)
      return { ms, height: parseFloat(css.height), y: box.y, paintHeight: box.height,
        scale: matrix.a, translateY: matrix.f, filter: css.filter }
    })
    for (const animation of animations) animation.finish()
    return { properties, frames }
  })
  assert.deepEqual(evidence.properties.map(({ property }) => property), ["filter", "height", "transform"])
  for (const property of evidence.properties) {
    assert.equal(property.easing, "cubic-bezier(0.22, 1, 0.36, 1)")
    assert.equal(property.duration, 450)
  }
  return evidence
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
    const waitForHeight = nested => page.waitForFunction(nested => {
      const node = document.querySelector('[data-testid="popup"]')
      return node?.hasAttribute("data-nested-drawer-open") === nested &&
        node.getAnimations().some(animation => animation.transitionProperty === "height")
    }, nested)
    await page.getByTestId("trigger").click()
    await popup.evaluate(async node => { await Promise.all(node.getAnimations().map(animation => animation.finished)) })
    await page.getByTestId("nested-trigger").click()
    await waitForHeight(true)
    const open = await sample(popup)
    await page.getByTestId("nested-popup").evaluate(async node => {
      await Promise.all(node.getAnimations().map(animation => animation.finished))
    })
    await page.keyboard.press("Escape")
    await waitForHeight(false)
    const close = await sample(popup)
    cases.push({ style, mode, open, close })
    await page.close()
  }
  const report = { browser: browser.version(), cases }
  const file = path.join(artifacts, "browser-drawer-stack-motion.json")
  await fs.writeFile(file, JSON.stringify(report, null, 2) + "\n")
  console.log(`Captured ${cases.length * 10} Drawer stack frames in Chromium ${report.browser}\n${file}`)
} finally {
  await browser?.close()
  await server.close()
}
