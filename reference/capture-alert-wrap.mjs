import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.resolve(root, "../artifacts")
const source = "The alert description has enough text to wrap and needs to avoid a short ending."
const port = 4437
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  server: { port, strictPort: true },
})
let browser
try {
  await fs.mkdir(artifacts, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ channel: "chrome" })
  const states = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 767, height: 220 } })
    try {
      await page.goto(`http://127.0.0.1:${port}/?scene=alert-layout&style=${style}&mode=${mode}`)
      const description = page.getByTestId("layout-description")
      await description.evaluate(async (element, source) => {
        await document.fonts.ready
        element.style.width = "168px"
        element.textContent = source
      }, source)
      for (const [phase, viewport, recipe] of [
        ["balance", 767, "balance"], ["pretty", 768, "pretty"], ["restored", 767, "balance"],
      ]) {
        await page.setViewportSize({width: viewport, height: 220})
        const actual = await description.evaluate((element) => {
          const text = element.firstChild
          const range = document.createRange()
          const lines = new Map()
          for (let i = 0; i < text.length; i += 1) {
            range.setStart(text, i)
            range.setEnd(text, i + 1)
            const top = range.getBoundingClientRect().top
            lines.set(top, (lines.get(top) ?? "") + text.data[i])
          }
          const bounds = element.getBoundingClientRect()
          return { recipe: getComputedStyle(element).textWrapStyle, size: [bounds.width, bounds.height],
            lines: [...lines.values()].map(line => line.trim()) }
        })
        assert.equal(actual.recipe, recipe)
        assert.deepEqual(actual.size, [168, 80])
        const expected = recipe === "pretty"
          ? ["The alert description", "has enough text to wrap", "and needs to avoid a", "short ending."]
          : ["The alert description", "has enough text to", "wrap and needs to", "avoid a short ending."]
        assert.deepEqual(actual.lines, expected)
        states.push({style, mode, phase, ...actual})
        await description.screenshot({path: path.join(artifacts, `browser-alert-wrap-${style}-${mode}-${phase}.png`)})
      }
    } finally { await page.close() }
  }
  await fs.writeFile(path.join(artifacts, "browser-alert-wrap.json"), JSON.stringify(states, null, 2) + "\n")
  console.log(`Alert description: ${states.length} pinned-browser wrap states`)
} finally {
  await browser?.close()
  await server.close()
}
