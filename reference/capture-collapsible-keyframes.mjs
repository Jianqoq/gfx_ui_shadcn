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
  cacheDir: path.join(artifacts, ".vite-collapsible-keyframes"),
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
  await page.goto("http://127.0.0.1:4278/collapsible-render.html?case=parts-keyframes")
  const panel = page.getByTestId("panel")
  const toggle = page.getByRole("button", { name: "Toggle details" })
  await panel.waitFor()
  const states = []
  const read = async action => states.push(await page.evaluate(action => {
    const panel = document.querySelector('[data-testid="panel"]')
    const trigger = document.querySelector('[data-testid="toggle"]')
    return {
      action, expanded: trigger.getAttribute("aria-expanded") === "true",
      present: !!panel,
      opacity: panel && Number(getComputedStyle(panel).opacity),
      x: panel && panel.getBoundingClientRect().x,
      mounts: window.disclosurePartState.mounts,
    }
  }, action))
  const seek = async (name, time) => {
    await page.waitForFunction(name => document.querySelector('[data-testid="panel"]')
      ?.getAnimations().some(motion => motion.animationName === name), name)
    await panel.evaluate((node, { name, time }) => {
      const animation = node.getAnimations().find(item => item.animationName === name)
      if (time === "finish") {
        animation.finish()
      } else {
        animation.pause()
        animation.currentTime = time
      }
    }, { name, time })
  }
  await read("initial")
  await toggle.click()
  await seek("disclosure-slide", 2000)
  await seek("disclosure-fade", 1000)
  await read("half-exit")
  await page.screenshot({ path: path.join(artifacts, "browser-collapsible-keyframes.png"), animations: "allow" })
  await seek("disclosure-fade", "finish")
  await read("short-end")

  await toggle.click()
  await seek("disclosure-enter", 0)
  await read("reverse")
  await seek("disclosure-enter", 1000)
  await read("half-entry")
  await seek("disclosure-enter", "finish")
  await read("open")

  await toggle.click()
  await seek("disclosure-slide", "finish")
  await seek("disclosure-fade", "finish")
  await panel.waitFor({ state: "detached" })
  await read("closed")
  await toggle.click()
  await seek("disclosure-enter", "finish")
  await read("remounted")
  assert.deepEqual(states.map(state => state.mounts), [1, 1, 1, 1, 1, 1, 1, 2])
  assert.deepEqual(errors, [])
  await fs.mkdir(artifacts, { recursive: true })
  await fs.writeFile(path.join(artifacts, "browser-collapsible-keyframes.json"), JSON.stringify(states, null, 2) + "\n")
  console.log(`${states.length} official Collapsible keyframe states captured`)
} finally {
  await browser?.close()
  await server.close()
}
