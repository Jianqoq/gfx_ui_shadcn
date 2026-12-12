import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const port = 4369
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["dropdown-menu.html"], include: ["@base-ui/react"] },
  server: { host: "127.0.0.1", port, strictPort: true, watch: null, ws: false }
})

async function capture(page, style, mode, modal, direction) {
  const url = new URL("http://127.0.0.1:" + port + "/dropdown-menu.html")
  url.search = new URLSearchParams({ style, mode, modal, direction })
  await page.goto(url.toString())
  const at = id => page.getByTestId(id)
  const trigger = at("trigger")
  await trigger.waitFor()
  await page.evaluate(() => document.fonts.ready)
  const snapshot = () => page.evaluate(() => ({
    open: document.querySelector('[data-testid="trigger"]').getAttribute("aria-expanded") === "true",
    events: window.menuEvents.splice(0)
  }))
  const samples = {}
  for (const target of ["trigger", "quick", "grid", "alphabetical", "disabled", "group-label", "copy", "near", "outside"]) {
    await trigger.hover()
    const rect = await trigger.boundingBox()
    await page.mouse.down()
    await at("menu").waitFor()
    const down = await snapshot()
    assert.deepEqual(down, { open: true, events: ["root:true:trigger-press"] })
    if (target === "near") {
      await page.mouse.move(rect.x + rect.width / 2, rect.y - 1)
    } else if (target !== "trigger") {
      if (target !== "quick") await page.waitForTimeout(220)
      const box = await at(target === "quick" ? "grid" : target).boundingBox()
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2)
    }
    await page.mouse.up()
    const up = await snapshot()
    samples[target] = up
    if (target === "trigger") {
      await page.mouse.down()
      await at("menu").waitFor({state:"hidden"})
      samples.toggle = await snapshot()
      await page.mouse.up()
      assert.deepEqual(await snapshot(), {open:false, events:[]})
    } else if (up.open) {
      await page.keyboard.press("Escape")
    }
    await at("menu").waitFor({state:"hidden"})
    await snapshot()
  }
  assert.deepEqual(samples.quick, {open:true, events:[]})
  assert.deepEqual(samples.grid.events, ["grid:false"])
  assert.deepEqual(samples.alphabetical.events, ["order:alphabetical"])
  assert.deepEqual(samples.copy.events, ["copy", "root:false:item-press"])
  assert.deepEqual(samples.outside.events, ["root:false:cancel-open"])
  return samples
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe"
  })
  const page = await browser.newPage({ reducedMotion: "reduce", viewport: { width:640, height:420 } })
  page.setDefaultTimeout(5000)
  const errors = []
  page.on("pageerror", err => errors.push(err.message))
  let samples
  for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) {
    for (const [modal,direction] of [[true,"ltr"],[false,"ltr"],[true,"rtl"]]) {
      const actual = await capture(page, style, mode, modal, direction)
      samples ??= actual
      assert.deepEqual(actual, samples)
      console.log(style, mode, modal, direction, Object.keys(actual).length, "press cases")
    }
  }
  assert.deepEqual(errors, [])
  const files = ["upstream/base/dropdown-menu.tsx", "upstream/base/button.tsx",
    "reference/dropdown-menu.html", "reference/dropdown-menu.tsx", "reference/capture-dropdown-press.mjs",
    "reference/document-theme.ts", "upstream/styles/nova.css", "upstream/styles/vega.css"]
  const sources = Object.fromEntries(await Promise.all(files.map(async name =>
    [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/dropdown-press-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, samples }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
