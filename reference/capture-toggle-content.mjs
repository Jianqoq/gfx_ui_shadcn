import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  server: { host: "127.0.0.1", port: 4285, strictPort: true },
})
const artifacts = path.join(repo, "artifacts")
await fs.mkdir(artifacts, { recursive: true })
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 400, height: 260 }, deviceScaleFactor: 1 })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    await page.goto("http://127.0.0.1:4285/toggle-content.html?" + new URLSearchParams({ style, mode }))
    const toggle = page.getByTestId("toggle")
    const child = page.getByTestId("child")
    const events = page.getByTestId("events")
    const phases = []
    const read = async (phase, pressed, focused, log, grouped = false) => {
      const item = page.getByTestId("item")
      assert.equal(await toggle.getAttribute("aria-pressed"), String(pressed), phase)
      assert.equal(await toggle.evaluate(node => node === document.activeElement), focused, phase)
      assert.equal(await item.getAttribute("aria-pressed"), String(grouped), phase)
      assert.equal(await item.evaluate(node => node === document.activeElement), grouped, phase)
      assert.equal(await events.textContent(), log, phase)
      const toggleBounds = await toggle.boundingBox()
      const itemBounds = await item.boundingBox()
      assert.ok(toggleBounds && itemBounds, phase)
      phases.push({
        phase, toggle: { pressed, focused, bounds: toggleBounds },
        item: { pressed: grouped, focused: grouped, bounds: itemBounds }, log,
      })
    }
    await toggle.waitFor()
    await page.evaluate(() => document.fonts.ready)
    await read("initial", false, false, "")
    await child.click()
    const clicked = "child wrapper change:true"
    await read("child", true, true, clicked)
    await page.keyboard.press("Space")
    const keyboard = clicked + " change:false"
    await read("space", false, true, keyboard)
    await page.getByTestId("stopped").click()
    const stopped = keyboard + " stopped"
    await read("stopped", false, true, stopped)
    await child.click({ button: "right" })
    await read("secondary", false, true, stopped)
    await child.hover()
    await page.mouse.down()
    await page.mouse.move(360, 230)
    await page.mouse.up()
    await read("release-outside", false, true, stopped)

    const transfer = async (from, to) => {
      await page.getByTestId(from).hover()
      await page.mouse.down()
      await page.getByTestId(to).hover()
      await page.mouse.up()
    }
    await transfer("child", "stopped")
    const sibling = stopped + " change:true"
    await read("cross-sibling", true, true, sibling)
    await transfer("stopped", "child")
    const reverse = sibling + " change:false"
    await read("cross-sibling-reverse", false, true, reverse)
    await transfer("child", "passive")
    const nested = reverse + " wrapper change:true"
    await read("cross-nested", true, true, nested)
    await transfer("passive", "child")
    const nestedReverse = nested + " wrapper change:false"
    await read("cross-nested-reverse", false, true, nestedReverse)
    await transfer("child", "group-child")
    await read("cross-control", false, true, nestedReverse)

    await page.getByTestId("group-child").click()
    await read("group-child", false, false, nestedReverse + " group-child item:true group:item", true)
    await page.mouse.move(360, 230)
    await page.screenshot({
      path: path.join(artifacts, ["browser-toggle-content", style, mode].join("-") + ".png"),
      animations: "disabled",
    })
    assert.deepEqual(errors, [])
    reports.push({ style, mode, phases })
    await page.close()
  }
  const paths = [
    "upstream/base/toggle.tsx", "upstream/base/toggle-group.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/package-lock.json", "reference/generate.mjs", "reference/toggle-content.html",
    "reference/toggle-content.tsx", "reference/capture-toggle-content.mjs",
    "reference/node_modules/@base-ui/react/toggle/Toggle.mjs",
    "reference/node_modules/@base-ui/react/toggle-group/ToggleGroup.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(paths.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/toggle-content-browser.json"), JSON.stringify({
    browser: await browser.version(), sources, reports,
  }, null, 2) + "\n")
  console.log(reports.length + " Toggle content scenes / " + reports.reduce((n, report) => n + report.phases.length, 0) + " states")
} finally {
  await browser?.close()
  await server.close()
}
