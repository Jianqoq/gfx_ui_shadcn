// Record real sequential focus and paint precedence from the pinned installed ButtonGroup.
import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const captures = path.resolve(root, "../artifacts")
const takeScreenshots = process.argv.includes("--capture")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(captures, ".vite-button-group-focus"),
  optimizeDeps: { entries: [path.join(root, "button-group-focus.html")] },
  server: { port: 4340, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  if (takeScreenshots) await fs.mkdir(captures, { recursive: true })
  const focus = async page => page.evaluate(() => {
    const node = document.activeElement
    return { id: node.dataset.testid, visible: node.matches(":focus-visible"), zIndex: getComputedStyle(node).zIndex }
  })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const orientation of ["horizontal", "vertical"]) {
    const page = await browser.newPage({ viewport: { width: 520, height: 420 } })
    await page.goto("http://127.0.0.1:4340/button-group-focus.html?" + new URLSearchParams({ style, mode, orientation }))
    await page.getByTestId("before").waitFor()
    await page.evaluate(() => document.fonts.ready)
    assert.equal(await page.getByRole("group", { name: "Modifiers" }).count(), 1)
    assert.equal(await page.getByRole("separator").count(), 1)
    const reverse = [], forward = []
    for (const id of ["before", "left", "authored", "right", "after"]) {
      await page.keyboard.press("Tab")
      const state = await focus(page)
      assert.equal(state.id, id, style + "/" + mode + "/" + orientation)
      assert.equal(state.visible, true)
      if (["left", "authored", "right"].includes(id)) assert.equal(state.zIndex, "10")
      if (id === "authored" && takeScreenshots) {
        await page.screenshot({ path: path.join(captures, "browser-button-group-focus-" + style + "-" + mode + "-" + orientation + ".png") })
      }
      forward.push(state)
    }
    for (const id of ["right", "authored", "left", "before"]) {
      await page.keyboard.press("Shift+Tab")
      const state = await focus(page)
      assert.equal(state.id, id)
      assert.equal(state.visible, true)
      reverse.push(state)
    }
    profiles.push({ style, mode, orientation, forward, reverse })
    await page.close()
  }
  const sources = {}
  for (const source of ["upstream/base/button-group.tsx", "upstream/base/separator.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css"]) {
    sources[source] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", source))).digest("hex")
  }
  await fs.writeFile(path.resolve(root, "../tests/fixtures/button-group-focus-browser.json"), JSON.stringify({ sources, profiles }, null, 2) + "\n")
  console.log("ButtonGroup:", profiles.length, "Chromium profiles,", profiles.reduce((sum, p) => sum + p.forward.length + p.reverse.length, 0), "Tab transfers")
} finally {
  await browser?.close()
  await server.close()
}
