// Record the selected source elements, including CSS-hidden and conditionally absent controls.
import assert from "node:assert/strict"
import fs from "node:fs/promises"
import { createHash } from "node:crypto"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.resolve(root, "../artifacts")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-bubble-control-source-tags"),
  optimizeDeps: { entries: [path.join(root, "bubble-control-source-tags.html")] },
  server: { port: 4302, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 360, height: 250 } })
  const themes = []
  let canonical
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto("http://127.0.0.1:4302/bubble-control-source-tags.html?" + new URLSearchParams({ style, mode }))
    await page.locator('[data-probe="chip"] [data-slot="combobox-chip"]').waitFor()
    const states = []
    for (const phase of ["initial", "disabled", "css-hidden", "custom", "restored"]) {
      await page.evaluate(phase => {
        window.dispatchEvent(new CustomEvent("change-control-phase", { detail: phase }))
      }, phase)
      await page.locator("main[data-phase=" + phase + "]").waitFor()
      const measured = await page.evaluate(() => {
        const probe = (name, selector) => {
          const root = document.querySelector("[data-probe=" + name + "]")
          const control = root.querySelector(selector)
          const style = getComputedStyle(root)
          return {
            tag: control?.tagName.toLowerCase() ?? null,
            matches: root.matches(":has(button)"),
            padding: [style.paddingLeft, style.paddingTop, style.paddingRight, style.paddingBottom].map(Number.parseFloat),
          }
        }
        return { select: probe("select", '[data-slot="select-trigger"]'), chip: probe("chip", '[data-slot="combobox-chip-remove"]') }
      })
      const matches = phase !== "custom"
      for (const [name, result] of Object.entries(measured)) {
        assert.equal(result.matches, matches, style + " " + mode + " " + phase + " " + name)
        assert.equal(result.tag, matches ? "button" : name === "select" ? "span" : null)
        assert.deepEqual(result.padding, matches ? [0, 0, 0, 0] : [6, 2, 6, 2])
      }
      states.push({ phase, ...measured })
      if (process.argv.includes("--capture") && (phase === "initial" || phase === "custom")) {
        await fs.mkdir(artifacts, { recursive: true })
        await page.screenshot({ path: path.join(artifacts, "browser-bubble-control-source-tags-" + style + "-" + mode + "-" + phase + ".png") })
      }
    }
    if (canonical) assert.deepEqual(states, canonical)
    canonical = states
    themes.push({ style, mode })
    console.log(style, mode, "10 source-tag and padding checks")
  }

  const sources = {}
  for (const name of ["base/bubble.tsx", "base/select.tsx", "base/combobox.tsx", "styles/nova.css", "styles/vega.css"]) {
    const relative = "upstream/" + name
    sources[relative] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", relative))).digest("hex")
  }
  await fs.writeFile(path.resolve(root, "../tests/fixtures/bubble-control-source-tags-browser.json"), JSON.stringify({ sources, themes, states: canonical }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
