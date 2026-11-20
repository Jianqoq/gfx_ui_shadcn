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
  cacheDir: path.join(artifacts, ".vite-bubble-navigation-source-tags"),
  optimizeDeps: { entries: [path.join(root, "bubble-navigation-source-tags.html")] },
  server: { port: 4317, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 550, height: 290 } })
  const profiles = []
  let canonical
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto("http://127.0.0.1:4317/bubble-navigation-source-tags.html?" + new URLSearchParams({ style, mode }))
    await page.locator('[data-probe="next"] [data-control]').waitFor()
    const states = []
    for (const phase of ["initial", "disabled", "css-hidden", "custom", "restored"]) {
      await page.evaluate(phase => window.dispatchEvent(new CustomEvent("change-navigation-phase", { detail: phase })), phase)
      await page.locator("main[data-phase=" + phase + "]").waitFor()
      const parts = await page.evaluate(() => Array.from(document.querySelectorAll("[data-probe]"), root => {
        const control = root.querySelector("[data-control]")
        const css = getComputedStyle(root)
        return {
          id: root.dataset.probe,
          tag: control.localName,
          slot: control.getAttribute("data-slot"),
          active: control.getAttribute("data-active"),
          button: root.matches(":has(button)"),
          padding: [css.paddingLeft, css.paddingTop, css.paddingRight, css.paddingBottom].map(Number.parseFloat),
        }
      }))
      assert.equal(parts.length, 5)
      for (const part of parts) {
        const expected = part.id === "trigger" ? (phase === "custom" ? "span" : "button") : "a"
        assert.equal(part.tag, expected, style + " " + mode + " " + JSON.stringify(part))
        assert.equal(part.button, expected === "button")
        assert.deepEqual(part.padding, part.button ? [0, 0, 0, 0] : [6, 2, 6, 2])
      }
      states.push({ phase, parts })
      if (phase === "initial" && process.argv.includes("--capture")) {
        await fs.mkdir(artifacts, { recursive: true })
        await page.screenshot({ path: path.join(artifacts, "browser-bubble-navigation-source-tags-" + style + "-" + mode + ".png") })
      }
    }
    if (canonical) assert.deepEqual(states, canonical)
    canonical = states
    profiles.push({ style, mode })
    console.log(style, mode, "25 source tag and padding checks")
  }
  const sources = {}
  for (const name of ["base/bubble.tsx", "base/navigation-menu.tsx", "base/pagination.tsx", "base/button.tsx", "styles/nova.css", "styles/vega.css"]) {
    const relative = "upstream/" + name
    sources[relative] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", relative))).digest("hex")
  }
  await fs.writeFile(path.resolve(root, "../tests/fixtures/bubble-navigation-source-tags-browser.json"), JSON.stringify({ sources, profiles, states: canonical }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
