import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const fixture = JSON.parse(await fs.readFile(
  path.resolve(root, "../tests/fixtures/alert-wrap-matrix-browser.json"), "utf8",
))
const port = 4437
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"), server: { port, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: "chrome" })
  let count = 0
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 767, height: 220 } })
    try {
      await page.goto(`http://127.0.0.1:${port}/?scene=alert-layout&style=${style}&mode=${mode}`)
      await page.evaluate(() => document.fonts.ready)
      const description = page.getByTestId("layout-description")
      for (const [viewport, recipe] of [[767, "balance"], [768, "pretty"]]) {
        await page.setViewportSize({ width: viewport, height: 220 })
        assert.equal(await description.evaluate(node => getComputedStyle(node).textWrapStyle), recipe)
        const samples = fixture.samples.filter(sample => sample[recipe])
        const actual = await description.evaluate((node, { samples, widths: defaultWidths }) => {
          return samples.map(({ text, widths = defaultWidths }) => {
            node.textContent = text
            const range = document.createRange()
            return widths.map(width => {
              node.style.width = `${width}px`
              if (node.getBoundingClientRect().width !== width) throw new Error(`Expected ${width}px`)
              const rows = new Map()
              for (let index = 0; index < text.length; index += 1) {
                range.setStart(node.firstChild, index)
                range.setEnd(node.firstChild, index + 1)
                const top = range.getBoundingClientRect().top
                rows.set(top, (rows.get(top) ?? "") + text[index])
              }
              return [...rows.values()].map(row => row.trim())
            })
          })
        }, { samples, widths: fixture.widths })
        for (const [index, sample] of samples.entries()) {
          assert.deepEqual(actual[index], sample[recipe], `${style}/${mode} ${recipe}: ${sample.text}`)
          count += (sample.widths ?? fixture.widths).length
        }
      }
    } finally {
      await page.close()
    }
  }
  console.log(`Alert wrap matrix: ${count} installed Chromium ${browser.version()} states`)
} finally {
  await browser?.close()
  await server.close()
}
