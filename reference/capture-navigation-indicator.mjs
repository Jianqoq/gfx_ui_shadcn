// Inspect the pinned official indicator without replacing its component or styles.
import fs from "node:fs/promises"
import path from "node:path"
import { createHash } from "node:crypto"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const files = [
  "upstream/base/navigation-menu.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
  "reference/navigation-menu.tsx", "reference/document-theme.ts", "reference/package-lock.json",
  "reference/capture-navigation-indicator.mjs",
]
const hashes = {}
for (const name of files) hashes[name] = createHash("sha256").update(await fs.readFile(path.join(root, "..", name))).digest("hex")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-navigation-indicator"),
  optimizeDeps: { entries: ["navigation-menu.html"], include: ["react", "react-dom/client", "@base-ui/react/navigation-menu"] },
  server: { port: 4203, strictPort: true },
})
let browser
try {
  await server.listen()
  await fs.mkdir(artifacts, { recursive: true })
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const cases = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 640, height: 420 } })
    try {
      await page.goto("http://127.0.0.1:4203/navigation-menu.html?" + new URLSearchParams({ style, mode }))
      await page.evaluate(() => document.fonts.ready)
      for (const phase of ["closed", "open"]) {
        if (phase === "open") {
          await page.getByTestId("explore").click()
          await page.getByTestId("overview").waitFor()
          await page.waitForTimeout(385)
        }
        const settings = [0, 2, 4, 7, 10, 14, 20].map(radius => ({ radius, height: 6 }))
        settings.push({ radius: 10, height: 10 }, { radius: 10, height: 20 })
        for (const { radius, height } of settings) {
          await page.evaluate(({ radius, height }) => {
            document.documentElement.style.setProperty("--radius", radius + "px")
            document.querySelector('[data-testid="indicator"]').style.height = height + "px"
          }, { radius, height })
          await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
          const reading = await page.getByTestId("indicator").evaluate(element => {
            const arrow = element.firstElementChild
            if (!arrow) throw new Error("Missing official indicator child")
            const css = getComputedStyle(arrow)
            const rootCss = getComputedStyle(element)
            const box = node => {
              const b = node.getBoundingClientRect()
              return { x: b.x, y: b.y, width: b.width, height: b.height }
            }
            return {
              root: { box: box(element), overflowX: rootCss.overflowX, overflowY: rootCss.overflowY,
                transform: rootCss.transform, rotate: rootCss.rotate, opacity: rootCss.opacity,
                state: element.getAttribute("data-state") },
              arrow: {
                box: box(arrow), width: parseFloat(css.width), height: parseFloat(css.height),
                top: parseFloat(css.top), transform: css.transform, rotate: css.rotate, origin: css.transformOrigin,
                corners: [css.borderTopLeftRadius, css.borderTopRightRadius, css.borderBottomLeftRadius, css.borderBottomRightRadius].map(parseFloat),
                fill: css.backgroundColor, shadow: css.boxShadow,
              },
            }
          })
          const name = "browser-navigation-indicator-" + style + "-" + mode + "-" + radius + "-h" + height + "-" + phase + ".png"
          await page.screenshot({ path: path.join(artifacts, name) })
          cases.push({ style, mode, phase, radius, height, ...reading, screenshot: name })
        }
      }
    } finally { await page.close() }
    console.log(style + "/" + mode + ": 18 authored radius/height/phase settings")
  }
  const result = { schema: 1, browser: browser.version(), sources: hashes, cases }
  const json = JSON.stringify(result, null, 2) + "\n"
  await fs.writeFile(path.join(root, "../tests/fixtures/navigation-indicator-browser.json"), json)
  await fs.writeFile(path.join(artifacts, "browser-navigation-indicator.json"), json)
} finally {
  await browser?.close()
  await server.close()
}
