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
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-line-height"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4260, strictPort: true },
})

async function verify(page, style, mode) {
  await page.goto("http://127.0.0.1:4260/" + entry + "?style=" + style + "&mode=" + mode)
  for (const size of ["default", "sm", "xs"]) {
    const matrices = await page.getByTestId("h-" + size).evaluate(root => {
      const content = root.querySelector('[data-slot="attachment-content"]')
      const title = root.querySelector('[data-slot="attachment-title"]')
      const description = root.querySelector('[data-slot="attachment-description"]')
      const parts = [root, content, title, description]
      const sizes = () => parts.map(element => {
        const css = getComputedStyle(element)
        return [parseFloat(css.fontSize), parseFloat(css.lineHeight)]
      })
      const original = sizes()
      root.style.fontSize = "21px"
      const inherited = sizes()
      title.style.fontSize = "24px"
      description.style.fontSize = "18px"
      const own = sizes()
      for (const element of [root, title, description]) element.style.removeProperty("font-size")
      return [original, inherited, own, sizes()]
    })
    const [original, inherited, own, restored] = matrices
    const medium = size === "default"
    const normalFont = medium ? 14 : 12
    const normalLine = medium ? 20 : 16
    assert.deepEqual(original, [[normalFont, normalLine], [normalFont, 1.25 * normalFont],
      [normalFont, 1.25 * normalFont], [12, 16]])
    assert.deepEqual(inherited, [[21, medium ? 30 : 28], [21, 26.25], [21, 26.25], [12, 16]])
    assert.deepEqual(own, [inherited[0], inherited[1], [24, 30], [18, 24]])
    assert.deepEqual(restored, original)
  }
  console.log(style, mode, "three size recipes preserve relative root, content, title and description line heights")
}

await server.listen()
let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ reducedMotion: "reduce" })
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) await verify(page, style, mode)
  }
} finally {
  await browser?.close()
  await server.close()
}
