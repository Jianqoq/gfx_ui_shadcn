import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const capture = process.argv.includes("--capture")
const artifacts = path.resolve(root, "../artifacts")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-button-group-separator"),
  optimizeDeps: { entries: [path.join(root, "button-group-separator.html")] },
  server: { port: 4348, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: {width: 480, height: 290} })
  if (capture) await fs.mkdir(artifacts, { recursive: true })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const orientation of ["horizontal", "vertical"]) {
    const url = "http://127.0.0.1:4348/button-group-separator.html?"
    await page.goto(url + new URLSearchParams({style, mode, orientation}))
    const authored = page.getByRole("group", {name: "Custom divider"})
    await authored.waitFor()
    await page.evaluate(() => document.fonts.ready)
    const retained = await authored.elementHandle()
    const states = []
    for (let phase = 0; phase < 4; phase++) {
      const parts = await page.locator("[data-group]").evaluate((group, retained) => {
        const origin = group.getBoundingClientRect()
        if (group.querySelector("[data-case=authored-divider]") !== retained) {
          throw new Error("official authored root was replaced")
        }
        return [...group.querySelectorAll(":scope > [data-case]")].map(part => {
          const rect = part.getBoundingClientRect()
          const style = getComputedStyle(part)
          return {
            id: part.dataset.case, bounds: [rect.x - origin.x, rect.y - origin.y, rect.width, rect.height],
            slot: part.getAttribute("data-slot"), orientation: part.getAttribute("data-orientation"),
            role: part.getAttribute("role"), accessible: part.getAttribute("aria-orientation"),
            margin: [style.marginTop, style.marginRight, style.marginBottom, style.marginLeft].map(parseFloat),
          }
        })
      }, retained)
      assert.equal(parts.length, 5)
      assert.equal(parts[1].slot, "button-group-separator")
      assert.equal(parts[1].orientation, "vertical")
      assert.equal(parts[2].orientation, ["vertical", "horizontal", "vertical", null][phase])
      assert.equal(parts[2].accessible, "vertical")
      assert.equal(parts[3].role, "group")
      assert.deepEqual(parts[3].bounds.slice(2), [48, 22])
      assert.deepEqual(parts[2].margin, [[1,0,1,0],[0,1,0,1],[1,0,1,0],[0,0,0,0]][phase])
      assert.equal(await authored.locator("[data-authored]").textContent(), "Mid")
      states.push({phase, parts})
      if (capture && (phase === 0 || phase === 1)) {
        await page.screenshot({path: path.join(artifacts, `browser-button-group-separator-${style}-${mode}-${orientation}-${phase}.png`)})
      }
      if (phase < 3) {
        await page.getByRole("button", {name: "Next layout"}).evaluate(button => button.click())
        await page.locator(`[data-phase="${phase + 1}"]`).waitFor()
      }
    }
    await page.getByRole("button", {name: "Before"}).focus()
    await page.keyboard.press("Tab")
    assert.equal(await authored.evaluate(node => node === document.activeElement), true)
    await page.keyboard.press("Tab")
    assert.equal(await page.getByRole("button", {name: "After"}).evaluate(node => node === document.activeElement), true)
    profiles.push({style, mode, orientation, states})
  }
  const sources = {}
  for (const name of [
    "upstream/base/button-group.tsx", "upstream/base/separator.tsx", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "assets/Inter.ttf", "reference/button-group-separator.tsx", "reference/package-lock.json",
  ]) sources[name] = createHash("sha256").update(await fs.readFile(path.join(root, "..", name))).digest("hex")
  const lines = ["{", '  "sources": ' + JSON.stringify(sources) + ",", '  "profiles": [']
  for (const [index, {style, mode, orientation, states}] of profiles.entries()) {
    lines.push('    {"style":' + JSON.stringify(style) + ',"mode":' + JSON.stringify(mode) + ',"orientation":' + JSON.stringify(orientation) + ',"states":[')
    lines.push(states.map(state => "      " + JSON.stringify(state)).join(",\n"))
    lines.push("    ]}" + (index < profiles.length - 1 ? "," : ""))
  }
  lines.push("  ]", "}", "")
  await fs.writeFile(path.join(root, "../tests/fixtures/button-group-separator-browser.json"), lines.join("\n"))
  console.log("ButtonGroup separator:", profiles.length, "profiles across four live states")
} finally {
  await browser?.close()
  await server.close()
}
