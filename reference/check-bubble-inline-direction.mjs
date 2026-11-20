// Measure live dir changes on the immutable, source-generated Bubble.
import assert from "node:assert/strict"
import fs from "node:fs/promises"
import { createHash } from "node:crypto"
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
  cacheDir: path.join(artifacts, ".vite-bubble-inline-direction"),
  optimizeDeps: { entries: [path.join(root, "bubble-inline-direction.html")] },
  server: { port: 4297, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 600, height: 650 } })
  const themes = []
  let canonical
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto("http://127.0.0.1:4297/bubble-inline-direction.html?" + new URLSearchParams({ style, mode }))
    await page.locator("[data-case=provider-only]").waitFor()
    await page.evaluate(() => document.fonts.ready)
    const states = []
    for (const direction of ["ltr", "rtl", "ltr"]) {
      const measured = await page.evaluate(direction => {
        document.querySelector("#authored-direction").dir = direction
        return [...document.querySelectorAll("[data-case]")].map(host => {
          const root = host.getBoundingClientRect()
          const shell = host.querySelector("[data-bubble]")
          const content = host.querySelector("[data-content]")
          const reaction = host.querySelector("[data-reactions]")
          const rect = element => {
            const box = element.getBoundingClientRect()
            return [box.x - root.x, box.y - root.y, box.width, box.height]
          }
          const ink = document.createRange()
          ink.selectNodeContents(content)
          return {
            id: host.dataset.case,
            ownDirection: getComputedStyle(content).direction,
            align: getComputedStyle(content).textAlign,
            shell: rect(shell), content: rect(content), reactions: rect(reaction),
            first: rect(host.querySelector("[data-first]")), second: rect(host.querySelector("[data-second]")),
            textLeft: ink.getBoundingClientRect().x - content.getBoundingClientRect().x,
          }
        })
      }, direction)
      states.push({ direction, cases: measured })
      if (capture && direction === "rtl") {
        await fs.mkdir(artifacts, { recursive: true })
        await page.screenshot({ path: path.join(artifacts, "browser-bubble-inline-direction-" + style + "-" + mode + ".png") })
      }
    }
    const [original, rtl, restored] = states
    const find = (state, name) => state.cases.find(item => item.id === name)
    assert.deepEqual(original, restored)
    assert.equal(find(rtl, "start-top").shell[0], 160)
    assert.equal(find(rtl, "end-bottom").shell[0], 0)
    assert.ok(find(original, "start-top").first[0] < find(original, "start-top").second[0])
    assert.ok(find(rtl, "start-top").first[0] > find(rtl, "start-top").second[0])
    const anchored = find(rtl, "start-top")
    assert.equal(anchored.reactions[0] - anchored.shell[0], 12)
    assert.equal(find(rtl, "button").align, "left")
    assert.equal(find(rtl, "button").textLeft, 13)
    assert.ok(find(rtl, "anchor").textLeft > 90)
    assert.deepEqual(find(rtl, "nested-ltr"), find(original, "nested-ltr"))
    assert.deepEqual(find(rtl, "provider-only"), find(original, "provider-only"))
    if (canonical) assert.deepEqual(states, canonical, style + " " + mode)
    canonical = states
    themes.push({ style, mode })
    console.log(style, mode, "18 layout-direction cases")
  }

  const sources = {}
  for (const relative of ["upstream/base/bubble.tsx", "upstream/base/direction.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css"]) {
    sources[relative] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", relative))).digest("hex")
  }
  await fs.writeFile(
    path.resolve(root, "../tests/fixtures/bubble-inline-direction-browser.json"),
    JSON.stringify({ sources, themes, states: canonical }, null, 2) + "\n"
  )
} finally {
  await browser?.close()
  await server.close()
}
