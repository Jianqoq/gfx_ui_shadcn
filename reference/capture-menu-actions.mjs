import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["menu-actions.html"], include: ["@base-ui/react"] },
  server: { host: "127.0.0.1", port: 4364, strictPort: true, watch: null, ws: false }
})
let browser
const reports = {}
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe"
  })
  for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) {
    const page = await browser.newPage({ reducedMotion: "reduce", viewport: { width: 800, height: 600 } })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    for (const kind of ["dropdown", "context", "bar"]) {
      const url = new URL("http://127.0.0.1:4364/menu-actions.html")
      url.search = new URLSearchParams({ kind, style, mode })
      await page.goto(url.toString(), { waitUntil: "networkidle" })
      const at = id => page.getByTestId(id)
      const read = id => at(id).evaluate(n => {
        const { testid, ...attrs } = n.dataset
        return attrs
      })
      const take = () => page.evaluate(() => window.log.splice(0))
      await at("trigger").click({button: kind === "context" ? "right" : "left"})
      await at("command").waitFor()
      await at("command").click()
      assert.deepEqual(await take(), ["command-press"])
      assert.ok(await at("menu").isVisible())
      const report = {}
      for (const id of ["command","grid","sort","name","date","locked","red","remove","more"]) report[id] = await read(id)
      const focus = () => page.evaluate(() => document.activeElement?.dataset.testid)
      await page.keyboard.press("ArrowDown")
      assert.equal(await focus(), "grid")
      await page.keyboard.press("ArrowUp")
      assert.equal(await focus(), "command")
      await page.keyboard.type("show")
      assert.equal(await focus(), "grid")
      await page.keyboard.press("Space")
      await page.keyboard.type("l")
      assert.deepEqual(await take(), [])
      assert.equal(await focus(), "reject")
      await page.keyboard.type("x")
      await at("grid").hover()
      await page.keyboard.press("Space")
      assert.deepEqual(await take(), ["grid-press"])
      assert.equal(await at("grid").getAttribute("aria-checked"), "false")
      await at("grid").click()
      assert.deepEqual(await take(), ["grid-press","grid:true"])
      assert.equal(await at("grid").getAttribute("aria-checked"), "true")
      report.gridOn = await read("grid")
      for (const target of ["name", "date"]) {
        await at(target).click()
        assert.deepEqual(await take(), ["press:" + target,"sort:" + target])
      }
      report.dateOn = await read("date")
      report.gridBlurred = await read("grid")
      await page.keyboard.press("ArrowDown")
      assert.ok(await at("red").evaluate(e => document.activeElement === e))
      report.dateBlurred = await read("date")
      await page.keyboard.press("Enter")
      assert.deepEqual(await take(), [])
      await page.keyboard.press("End")
      await page.keyboard.press("ArrowRight")
      await at("nested").waitFor()
      report.expanded = await read("more")
      await page.keyboard.press("ArrowLeft")
      await page.keyboard.press("Home")
      await page.keyboard.press("Enter")
      await at("menu").waitFor({state:"hidden"})
      assert.deepEqual(await take(), ["command-press", "root:false:item-press"])
      const open = () => at("trigger").click({ button: kind === "context" ? "right" : "left" })
      await open()
      await at("reject").click()
      assert.deepEqual(await take(), ["rejected", "root:false:item-press"])
      await at("menu").waitFor({state:"hidden"})
      if (kind === "bar") {
        for (const id of ["grid", "date"]) {
          await at("trigger").hover()
          await page.mouse.down()
          await at(id).waitFor()
          await page.waitForTimeout(220)
          await at(id).hover()
          await page.mouse.up()
          assert.deepEqual(await take(), id === "grid" ? ["grid-press", "grid:true"] : ["press:date", "sort:date"])
          assert.equal(await at(id).getAttribute("aria-checked"), "true")
          await page.keyboard.press("Escape")
          await at("menu").waitFor({state:"hidden"})
          await take()
        }
      }
      reports[kind] ??= report
      assert.deepEqual(report, reports[kind])
      console.log(style, mode, kind, "navigation, typeahead, press order, cancellation, radio selection and submenu passed")
    }
    assert.deepEqual(errors, [])
    await page.close()
  }
  const files = [
    ...["dropdown-menu", "context-menu", "menubar"].map(s => "upstream/base/" + s + ".tsx"),
    "reference/menu-actions.html", "reference/menu-actions.tsx", "reference/capture-menu-actions.mjs",
    "reference/document-theme.ts", "upstream/styles/nova.css", "upstream/styles/vega.css"
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async name =>
    [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/menu-actions-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
