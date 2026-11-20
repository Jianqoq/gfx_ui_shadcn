// Source elements and the settled geometry of actual nested reaction bubbles.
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
  cacheDir: path.join(artifacts, ".vite-bubble-positioning"),
  optimizeDeps: { entries: [path.join(root, "bubble-positioning.html")] },
  server: { port: 4304, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 480, height: 640 } })
  const themes = []
  let canonical
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto("http://127.0.0.1:4304/bubble-positioning.html?" + new URLSearchParams({ style, mode }))
    await page.locator('[data-probe="custom-bottom"]').waitFor()
    const states = []
    for (const phase of ["default", "positioned", "restored"]) {
      await page.evaluate(phase => {
        window.dispatchEvent(new CustomEvent("change-bubble-position", { detail: phase }))
      }, phase)
      await page.locator("main[data-phase=" + phase + "]").waitFor()
      const measured = await page.evaluate(() => Array.from(document.querySelectorAll("[data-probe]"), probe => {
        const origin = probe.getBoundingClientRect()
        const shell = probe.querySelector("[data-shell]")
        const wrapper = probe.querySelector("[data-wrapper]")
        const reaction = probe.querySelector("[data-reaction]")
        const chip = probe.querySelector("[data-chip]")
        const box = element => {
          const rect = element.getBoundingClientRect()
          return [rect.x - origin.x, rect.y - origin.y, rect.width, rect.height]
        }
        const chipBox = chip.getBoundingClientRect()
        const atCenter = document.elementFromPoint(chipBox.x + chipBox.width / 2, chipBox.y + chipBox.height / 2)
        return {
          id: probe.dataset.probe,
          hit: reaction.contains(atCenter),
          shell: box(shell), wrapper: box(wrapper), reaction: box(reaction), chip: box(chip),
          position: getComputedStyle(wrapper).position,
          containingBlock: reaction.offsetParent === wrapper ? "wrapper" : reaction.offsetParent === shell ? "shell" : "other",
        }
      }))
      for (const row of measured) {
        assert.equal(row.position, phase === "positioned" ? "relative" : "static", row.id)
        assert.equal(row.containingBlock, phase === "positioned" ? "wrapper" : "shell", row.id)
        assert.equal(row.hit, !(phase === "positioned" && row.id.startsWith("content-")), row.id)
        const block = phase === "positioned" ? row.wrapper : row.shell
        const border = phase === "positioned" && row.id.startsWith("content-") ? 1 : 0
        if (row.id.endsWith("-top")) {
          assert.equal(row.reaction[0] - block[0], 12 + border)
        } else {
          assert.equal(block[0] + block[2] - row.reaction[0] - row.reaction[2], 12 + border)
        }
      }
      states.push({ phase, cases: measured })
      if (process.argv.includes("--capture") && phase !== "restored") {
        await fs.mkdir(artifacts, { recursive: true })
        await page.screenshot({ path: path.join(artifacts, "browser-bubble-positioning-" + style + "-" + mode + "-" + phase + ".png") })
      }
    }
    assert.deepEqual(states[0].cases, states[2].cases)
    if (canonical) assert.deepEqual(states, canonical)
    canonical = states
    themes.push({ style, mode })
    console.log(style, mode, "15 containing-block checks")
  }

  const sources = {}
  for (const name of ["base/bubble.tsx", "styles/nova.css", "styles/vega.css"]) {
    const relative = "upstream/" + name
    sources[relative] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", relative))).digest("hex")
  }
  await fs.writeFile(path.resolve(root, "../tests/fixtures/bubble-positioning-browser.json"), JSON.stringify({ sources, themes, states: canonical }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
