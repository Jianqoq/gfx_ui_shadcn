// The pinned Bubble selectors match source elements under the reactions root.
import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-bubble-reaction-padding"),
  server: { port: 4287, strictPort: true },
})
const expected = [[6, 2], [0, 0], [0, 0], [0, 0], [6, 2], [0, 0], [6, 2]]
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
      await page.goto("http://127.0.0.1:4287/?scene=bubbles&reaction-padding&style=" + style + "&mode=" + mode)
      const results = await page.getByTestId("reaction-padding").evaluate(reactions => {
        const wrapper = reactions.querySelector("[data-testid=reaction-child-wrapper]")
        const button = reactions.querySelector("[data-testid=actual-reaction]")
        const outside = reactions.parentElement.querySelector("[data-testid=outside-reactions]")
        const padding = () => {
          const p = getComputedStyle(reactions)
          return [parseFloat(p.paddingLeft), parseFloat(p.paddingTop)]
        }
        button.remove()
        const samples = [padding()]
        wrapper.append(button)
        samples.push(padding())
        button.disabled = true
        samples.push(padding())
        button.style.display = "none"
        samples.push(padding())
        button.style.removeProperty("display")
        outside.append(button)
        samples.push(padding())
        wrapper.append(button)
        samples.push(padding())
        button.remove()
        samples.push(padding())
        return samples
      })
      assert.deepEqual(results, expected, style + " " + mode)
      console.log(style, mode, JSON.stringify(results))
    }
  }
} finally {
  await browser?.close()
  await server.close()
}
