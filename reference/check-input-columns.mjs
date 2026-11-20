import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.resolve(root, "../artifacts")
const capture = process.argv.includes("--capture")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-input-columns"),
  optimizeDeps: { entries: [path.join(root, "input-columns.html")] },
  server: { port: 4347, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage()
  if (capture) await fs.mkdir(artifacts, { recursive: true })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const width of [520, 920]) {
      await page.setViewportSize({ width, height: 340 })
      await page.goto("http://127.0.0.1:4347/input-columns.html?" + new URLSearchParams({ style, mode }))
      const input = page.locator("[data-editor=grouped]")
      await input.waitFor()
      await page.evaluate(() => document.fonts.ready)
      const baseline = await page.locator("[data-editor]").evaluateAll(editors => {
        const widths = () => editors.map(editor => editor.getBoundingClientRect().width)
        const defaultWidths = widths()
        const changes = [1, 10, 20, 30].map(columns => {
          editors.forEach(editor => editor.size = columns)
          return { columns, widths: widths() }
        })
        editors.forEach(editor => editor.removeAttribute("size"))
        return { defaultWidths, changes }
      })
      assert.deepEqual(baseline.defaultWidths, baseline.changes[2].widths)
      assert.ok(baseline.changes[0].widths[0] < baseline.changes[3].widths[0])
      assert.ok(baseline.changes[0].widths[1] < baseline.changes[3].widths[1])
      assert.ok(baseline.changes.every(change => change.widths[2] === 128))
      await input.focus()
      await input.evaluate(editor => editor.setSelectionRange(0, 4))
      const toggle = page.getByRole("button", { name: "Toggle columns" })
      await toggle.evaluate(button => button.click())
      await page.waitForFunction(() => document.querySelector("[data-editor=grouped]").size === 10)
      assert.deepEqual(await input.evaluate(editor => [editor === document.activeElement, editor.selectionStart, editor.selectionEnd]), [true, 0, 4])
      const current = () => input.evaluate(editor => editor.getBoundingClientRect().width)
      assert.equal(await current(), baseline.changes[1].widths[1])
      await page.keyboard.type("Cash in this account, including funds held for settlement.")
      assert.match(await input.inputValue(), /^Cash in this account, /)
      assert.equal(await current(), baseline.changes[1].widths[1])
      if (capture) await page.screenshot({ path: path.join(artifacts, `browser-input-columns-${style}-${mode}-${width}.png`) })
      await toggle.evaluate(button => button.click())
      await page.waitForFunction(() => !document.querySelector("[data-editor=grouped]").hasAttribute("size"))
      assert.equal(await current(), baseline.defaultWidths[1])
      profiles.push({ style, mode, width, ...baseline })
    }
  }
  const sources = {}
  for (const file of [
    "upstream/base/input.tsx", "upstream/base/input-group.tsx", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "assets/Inter.ttf", "reference/package-lock.json", "reference/input-columns.tsx",
  ]) {
    sources[file] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", file))).digest("hex")
  }
  const lines = ["{", '  "sources": ' + JSON.stringify(sources) + ",", '  "profiles": [',
    profiles.map(profile => "    " + JSON.stringify(profile)).join(",\n"), "  ]", "}", ""]
  await fs.writeFile(path.resolve(root, "../tests/fixtures/input-columns-browser.json"), lines.join("\n"))
  console.log("Input columns:", profiles.length, "browser profiles, three editors and four explicit sizes each")
} finally {
  await browser?.close()
  await server.close()
}
