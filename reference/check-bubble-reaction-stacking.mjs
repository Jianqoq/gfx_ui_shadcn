// Pointer ownership comes from the real pinned DOM and its z-index.
import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-bubble-reaction-stacking"),
  server: { port: 4288, strictPort: true },
})
const expected = ["stack-reaction", "stack-cover", "stack-reaction"]
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 640, height: 840 } })
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      for (const side of ["bottom", "top"]) {
        const search = new URLSearchParams({ scene: "bubbles", "reaction-stacking": "1", style, mode, side })
        await page.goto("http://127.0.0.1:4288/?" + search)
        const targets = await page.getByTestId("stack-reaction").evaluate(reaction => {
          const cover = reaction.parentElement.nextElementSibling
          const bounds = reaction.getBoundingClientRect()
          const x = bounds.x + bounds.width / 2
          const y = bounds.y + bounds.height / 2
          return ["auto", "11", "auto"].map(layer => {
            cover.style.zIndex = layer
            return document.elementFromPoint(x, y)?.closest("[data-testid]")?.getAttribute("data-testid")
          })
        })
        assert.deepEqual(targets, expected, [style, mode, side].join(" "))
        console.log(style, mode, side, targets.join(", "))
      }
    }
  }
} finally {
  await browser?.close()
  await server.close()
}
