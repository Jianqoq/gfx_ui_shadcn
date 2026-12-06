import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-collapsible-keyframe-dimensions"),
  optimizeDeps: { entries: ["collapsible-render.html"] },
  server: { port: 4278, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 360, height: 220 } })
  const errors = []
  page.on("pageerror", error => errors.push(error.message))
  await page.goto("http://127.0.0.1:4278/collapsible-render.html?case=parts-dimensions")
  const panel = page.getByTestId("panel")
  const toggle = page.getByRole("button", { name: "Toggle details" })
  const dimensions = node => ({
    width: node.style.getPropertyValue("--collapsible-panel-width"),
    height: node.style.getPropertyValue("--collapsible-panel-height"),
    displayed: node.getBoundingClientRect().height,
  })
  const read = () => panel.evaluate(dimensions)
  const sample = async name => {
    await page.waitForFunction(name => {
      const node = document.querySelector('[data-testid="panel"]')
      return node?.style.getPropertyValue("--collapsible-panel-height") !== "auto" &&
        node?.getAnimations().some(motion => motion.animationName === name)
    }, name)
    await panel.evaluate((node, name) => {
      const motion = node.getAnimations().find(animation => animation.animationName === name)
      motion.pause()
      motion.currentTime = 2000
    }, name)
  }
  const finish = () => panel.evaluate(node => node.getAnimations().forEach(motion => motion.finish()))
  const settled = () => page.waitForFunction(() => document.querySelector('[data-testid="panel"]')
    ?.style.getPropertyValue("--collapsible-panel-height") === "auto")
  await toggle.click()
  await sample("dimensions-enter")
  const entering = await read()
  await panel.evaluate(node => {
    node.style.width = "196px"
    node.querySelector('[data-testid="body"]').style.height = "65px"
  })
  const editedDuringEntry = await read()
  await finish()
  await settled()
  const open = await read()
  await toggle.click()
  await sample("dimensions-exit")
  const exiting = await read()
  await fs.mkdir(artifacts, { recursive: true })
  await page.screenshot({ path: path.join(artifacts, "browser-collapsible-keyframe-dimensions.png") })
  await panel.evaluate(node => {
    node.querySelector('[data-testid="body"]').style.height = "78px"
  })
  const editedDuringExit = await read()
  await finish()
  await panel.waitFor({ state: "hidden" })
  const closed = await read()
  assert.deepEqual(errors, [])
  const report = { entering, editedDuringEntry, open, exiting, editedDuringExit, closed }
  await fs.writeFile(path.join(artifacts, "browser-collapsible-keyframe-dimensions.json"), JSON.stringify(report, null, 2) + "\n")
  console.log(JSON.stringify(report))
} finally {
  await browser?.close()
  await server.close()
}
