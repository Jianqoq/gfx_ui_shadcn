import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: {
    entries: ["toggle-group-layout.html"],
    include: [
      "react", "react/jsx-runtime", "react/jsx-dev-runtime", "react-dom", "react-dom/client",
      "@base-ui/react/toggle", "@base-ui/react/toggle-group",
      "class-variance-authority", "clsx", "tailwind-merge",
    ],
  },
  server: { host: "127.0.0.1", port: 4307, strictPort: true },
})
let browser
const reports = []
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const orientation of ["horizontal", "vertical"]) for (const change of ["spacing", "size"]) {
      const page = await browser.newPage({ viewport: { width: 370, height: 190 }, deviceScaleFactor: 1 })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      await page.goto("http://127.0.0.1:4307/toggle-group-layout.html?" + new URLSearchParams({
        style, mode, orientation, change,
      }))
      await page.getByTestId("first").waitFor()
      await page.evaluate(() => document.fonts.ready)
      const result = await page.evaluate(() => {
        const byId = id => document.querySelector('[data-testid="' + id + '"]')
        const group = byId("group")
        const items = [byId("first"), byId("second")]
        const px = value => Number.parseFloat(value)
        const measure = () => {
          const root = group.getBoundingClientRect()
          return {
            gap: px(getComputedStyle(group).gap),
            group: [root.width, root.height],
            items: items.map(item => {
              const rect = item.getBoundingClientRect()
              const css = getComputedStyle(item)
              const icon = item.querySelector("svg")?.getBoundingClientRect()
              return {
                bounds: [rect.x - root.x, rect.y - root.y, rect.width, rect.height],
                padding: [px(css.paddingLeft), px(css.paddingRight)],
                radii: [css.borderTopLeftRadius, css.borderTopRightRadius,
                  css.borderBottomRightRadius, css.borderBottomLeftRadius].map(px),
                borders: [css.borderTopWidth, css.borderRightWidth,
                  css.borderBottomWidth, css.borderLeftWidth].map(px),
                font: px(css.fontSize),
                icon: icon ? [icon.width, icon.height] : null,
                pressed: item.getAttribute("aria-pressed") === "true",
              }
            }),
          }
        }
        const transitions = () => items.flatMap(item => item.getAnimations()
          .filter(animation => animation.transitionProperty))
        const advance = (animations, ms) => {
          for (const animation of animations) animation.currentTime = ms
        }
        const sample = (times, hold) => {
          measure()
          const animations = transitions()
          for (const animation of animations) animation.pause()
          const durations = animations.map(animation => ({
            item: animation.effect.target.dataset.testid,
            property: animation.transitionProperty,
            milliseconds: Number(animation.effect.getTiming().duration),
          }))
          const frames = times.map(ms => {
            advance(animations, ms)
            return { ms, ...measure() }
          })
          if (hold !== undefined) {
            advance(animations, hold)
            measure()
          }
          return { durations, frames }
        }
        const toggle = () => byId("change").click()
        const rest = measure()
        const restTransitions = transitions().map(animation => animation.transitionProperty)
        toggle()
        const forward = sample([0, 37.5, 75, 150], 37.5)
        toggle()
        const reverse = sample([0, 17.744, 35.489])
        return { rest, restTransitions, forward, reverse, retained: items.every(item => byId(item.dataset.testid) === item) }
      })
      assert.deepEqual(errors, [])
      assert.ok(result.retained)
      assert.deepEqual(result.restTransitions, [])
      assert.equal(result.rest.items[1].pressed, true)
      const changesHeight = result.forward.durations.some(value => value.property === "height")
      assert.equal(changesHeight, style === "nova" && change === "size")
      reports.push({ style, mode, orientation, change, ...result })
      await page.close()
    }
  }
  const paths = [
    "upstream/base/toggle.tsx", "upstream/base/toggle-group.tsx",
    "upstream/styles/nova.css", "upstream/styles/vega.css", "reference/package-lock.json",
    "reference/generate.mjs", "reference/toggle-group-layout.html", "reference/toggle-group-layout.tsx",
    "reference/capture-toggle-group-layout.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(paths.map(async source =>
    [source, createHash("sha256").update(await fs.readFile(path.join(repo, source))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/toggle-group-layout-browser.json"), JSON.stringify({
    browser: await browser.version(), sources, reports,
  }, null, 2) + "\n")
  console.log(reports.length + " ToggleGroup live layout scenes / " +
    reports.reduce((count, report) => count + report.forward.frames.length + report.reverse.frames.length, 0) + " frames")
} finally {
  await browser?.close()
  await server.close()
}
