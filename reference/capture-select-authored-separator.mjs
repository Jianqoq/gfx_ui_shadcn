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
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["select-authored-separator.html"] },
  server: { host: "127.0.0.1", port: 4340, strictPort: true, watch: null, ws: false },
})
const actions = [
  ["initial"],
  ["horizontal", "horizontal"],
  ["marker-overridden", "marker"],
  ["aria-overridden", "aria"],
  ["marker-restored", "reset-marker"],
  ["resized", "resize"],
  ["inert-click", "click"],
  ["pointer-enabled", "enable-pointer"],
  ["author-click", "click"],
  ["reset", "reset"],
  ["inert-again", "click"],
]
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 360, height: 200 } })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const url = new URL("http://127.0.0.1:4340/select-authored-separator.html")
    url.searchParams.set("style", style)
    url.searchParams.set("mode", mode)
    await page.goto(url.toString())
    const rule = page.getByTestId("rule")
    await rule.waitFor()
    const states = {}
    for (const [phase, action] of actions) {
      if (action === "click") {
        const box = await rule.boundingBox()
        await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2)
      } else if (action) {
        await page.evaluate(action => window.dispatchEvent(new CustomEvent("select-separator-command", { detail: action })), action)
      }
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
      assert.deepEqual(errors, [], [style, mode, phase].join("/"))
      states[phase] = await page.getByTestId("stage").evaluate(stage => {
        const stock = stage.querySelector('[data-testid="stock"]')
        const rule = stage.querySelector('[data-testid="rule"]')
        const mark = rule.querySelector('[data-testid="mark"]')
        const frame = stage.getBoundingClientRect()
        const rect = element => {
          const box = element.getBoundingClientRect()
          return [box.x - frame.x, box.y - frame.y, box.width, box.height]
        }
        const state = node => ({
          box: rect(node),
          role: node.getAttribute("role"),
          orientation: node.getAttribute("aria-orientation"),
          marker: node.getAttribute("data-orientation"),
          pointer: getComputedStyle(node).pointerEvents,
          slot: node.dataset.slot,
        })
        return {
          stock: state(stock),
          rule: { ...state(rule), state: rule.dataset.state, tag: rule.tagName, author: rule.dataset.author },
          mark: rect(mark),
          events: JSON.parse(stage.parentElement.querySelector('[data-testid="events"]').textContent),
        }
      })
    }
    assert.deepEqual(states.initial.stock.box, [0, 20, 260, 1])
    assert.deepEqual(states.initial.rule.box, [0, 39, 260, 1])
    assert.equal(states.initial.rule.orientation, "vertical")
    assert.equal(states["marker-overridden"].rule.marker, "diagonal")
    assert.equal(states["aria-overridden"].rule.orientation, "vertical")
    assert.equal(states["aria-overridden"].rule.state, "horizontal")
    assert.deepEqual(states["inert-click"].events, { rootClicks: 0, stageClicks: 1 })
    assert.deepEqual(states["author-click"].events, { rootClicks: 1, stageClicks: 1 })
    assert.deepEqual(states["inert-again"].events, { rootClicks: 1, stageClicks: 2 })
    reports.push({ style, mode, states })
    await page.close()
  }
  const files = [
    "upstream/base/select.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/node_modules/@base-ui/react/select/index.parts.mjs",
    "reference/node_modules/@base-ui/react/separator/Separator.mjs",
    "reference/select-authored-separator.html", "reference/select-authored-separator.tsx",
    "reference/capture-select-authored-separator.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-authored-separator-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(reports.length, "official authored Select Separator profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
