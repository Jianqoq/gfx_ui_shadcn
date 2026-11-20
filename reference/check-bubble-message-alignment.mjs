// The pinned components emit the real named group and selector classes.
import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  server: { port: 4284, strictPort: true },
})
const states = [
  ["start", "start", 0],
  ["end", "start", 120],
  ["start", "end", 120],
  ["end", "start", 120],
  ["start", "start", 0],
]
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
      await page.goto("http://127.0.0.1:4284/?scene=bubbles&message-align&style=" + style + "&mode=" + mode)
      const wrapper = page.getByTestId("alignment-wrapper")
      const offsets = await wrapper.evaluate((container, states) => {
        const message = container.parentElement
        const bubble = container.firstElementChild
        return states.map(([messageAlign, bubbleAlign]) => {
          message.setAttribute("data-align", messageAlign)
          bubble.setAttribute("data-align", bubbleAlign)
          return bubble.getBoundingClientRect().left - container.getBoundingClientRect().left
        })
      }, states)
      assert.deepEqual(offsets, states.map(state => state[2]), style + " " + mode)
      console.log(style, mode, offsets.join(", "))
    }
  }
} finally {
  await browser?.close()
  await server.close()
}
