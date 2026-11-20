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
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-media-svg"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4254, strictPort: true },
})

async function run(page, style, mode) {
  await page.goto("http://127.0.0.1:4254/" + entry + "?style=" + style + "&mode=" + mode)
  await page.getByTestId("h-default-media").locator("svg").waitFor()
  await page.addStyleTag({ content: ".size-authored { width: 29px; height: 21px }" })
  for (const [orientation, defaultSize] of [["h", 16], ["v", 24]]) {
    for (const size of ["default", "sm", "xs"]) {
      const media = page.getByTestId(orientation + "-" + size + "-media")
      const measure = () => media.evaluate(element => {
        const child = element.querySelector("svg")
        const style = getComputedStyle(child)
        const { width, height } = child.getBoundingClientRect()
        return [width, height, style.pointerEvents, style.stroke === getComputedStyle(element).color]
      })
      const expected = size === "xs" ? 14 : defaultSize
      assert.deepEqual(await measure(), [expected, expected, "none", true])
      await media.evaluate(element => {
        const nested = document.createElement("div")
        const child = element.querySelector("svg")
        element.appendChild(nested).appendChild(child)
      })
      assert.deepEqual(await measure(), [expected, expected, "none", true])
      await media.evaluate(element => {
        const child = element.querySelector("svg")
        element.replaceChildren(child)
        child.classList.add("size-authored")
      })
      assert.deepEqual(await measure(), [size === "xs" ? 28 : 29, 21, "none", true])
    }
  }
}

await server.listen()
let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const page = await browser.newPage({ viewport: { width: 900, height: 900 }, reducedMotion: "reduce" })
      try {
        await run(page, style, mode)
        console.log(style, mode, "plain, wrapped and explicitly sized SVGs match 18 source cases")
      } finally {
        await page.close()
      }
    }
  }
} finally {
  await browser?.close()
  await server.close()
}
