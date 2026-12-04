import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import path from "node:path"
import fs from "node:fs/promises"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const port = 4359
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-grid"),
  optimizeDeps: { entries: ["combobox-grid.html"] },
  server: { port, strictPort: true, watch: null },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const reports = []
  for (const rows of ["implicit", "authored"]) {
    for (const direction of ["ltr", "rtl"]) {
      for (const loop of ["true", "false"]) {
        const page = await browser.newPage({ viewport: { width: 540, height: 420 } })
        try {
          const input = page.getByTestId("input")
          const query = new URLSearchParams({ rows, direction, loop })
          await page.goto("http://127.0.0.1:" + port + "/combobox-grid.html?" + query)
          await input.focus()
          await input.evaluate(element => element.setSelectionRange(2, 2))
          const states = []
          async function record(stage) {
            await input.evaluate(() => new Promise(resolve => {
              requestAnimationFrame(() => requestAnimationFrame(() => resolve(null)))
            }))
            const state = await input.evaluate((element, stage) => {
              const id = element.getAttribute("aria-activedescendant")
              const highlighted = id ? document.getElementById(id) : null
              const list = document.querySelector('[data-testid="list"]')
              return {
                stage,
                expanded: element.getAttribute("aria-expanded"),
                popup: element.getAttribute("aria-haspopup"),
                focus: document.activeElement?.getAttribute("data-testid"),
                caret: [element.selectionStart, element.selectionEnd],
                active: highlighted?.getAttribute("data-testid") ?? null,
                role: list?.getAttribute("role") ?? null,
                orientation: list?.getAttribute("aria-orientation") ?? null,
                itemRoles: Array.from(list?.querySelectorAll('[role="row"], [role="option"], [role="gridcell"]') ?? [],
                  node => node.getAttribute("role")),
                events: window.comboboxGridEvents.splice(0),
              }
            }, stage)
            states.push(state)
          }
          const key = async (value, stage = value) => {
            await page.keyboard.press(value)
            await record(stage)
          }
          await key("ArrowLeft", "closed-caret")
          await key("ArrowDown", "closed-arrow-down")
          if (await input.getAttribute("aria-expanded") === "false") {
            await input.click()
            await page.getByTestId("list").waitFor()
          }
          await record("open")
          await input.evaluate(element => element.setSelectionRange(1, 1))
          await key("ArrowRight", "open-caret")
          await key("ArrowDown", "highlight-first")
          const forward = direction === "ltr" ? "ArrowRight" : "ArrowLeft"
          const backward = direction === "ltr" ? "ArrowLeft" : "ArrowRight"
          await key(forward, "towards-disabled")
          await key(forward, "next-enabled")
          await key("ArrowDown", "vertical-down")
          await key("ArrowDown", "vertical-next")
          await key("ArrowUp", "vertical-up")
          await key(backward, "horizontal-previous")
          await page.evaluate(value => window.setComboboxGridDirection(value), direction === "ltr" ? "rtl" : "ltr")
          await key(forward, "live-direction")
          await key("Enter", "select")
          const byStage = Object.fromEntries(states.map(state => [state.stage, state]))
          assert.deepEqual(byStage["closed-caret"].caret, [1, 1])
          assert.equal(byStage["closed-arrow-down"].expanded, "false")
          assert.deepEqual(byStage["open-caret"].caret, [2, 2])
          assert.equal(byStage["open-caret"].active, null)
          assert.ok(states.every(state => state.popup === "grid" && state.focus === "input"))
          assert.equal(byStage.open.role, "grid")
          assert.deepEqual(byStage.open.itemRoles, rows === "authored"
            ? ["row", "gridcell", "gridcell", "gridcell", "row", "gridcell", "row", "gridcell", "gridcell"]
            : Array(6).fill("option"))
          assert.equal(byStage["highlight-first"].active, "Amber")
          assert.equal(byStage["towards-disabled"].active, "Berry")
          assert.equal(byStage["next-enabled"].active, "Cherry")
          assert.equal(byStage["vertical-down"].active, rows === "authored" ? "Date" : "Elder")
          assert.equal(byStage["vertical-next"].active,
            rows === "authored" ? "Elder" : loop === "true" ? "Amber" : "Elder")
          if (rows === "authored") {
            assert.equal(byStage["live-direction"].active, "Berry")
            assert.ok(!byStage.select.events.some(event => event[0] === "value"))
            assert.equal(byStage.select.expanded, "true")
          } else {
            assert.equal(byStage.select.expanded, "false")
          }
          reports.push({ rows, direction, loop: loop === "true", states })
          console.log(rows, direction, loop, states.map(state => state.active ?? "-").join(" "))
        } finally {
          await page.close()
        }
      }
    }
  }
  const artifacts = path.join(root, "../artifacts")
  await fs.mkdir(artifacts, { recursive: true })
  await fs.writeFile(path.join(artifacts, "combobox-grid-browser.json"),
    JSON.stringify({ browser: browser.version(), reports }, null, 2) + "\n")
  const project = path.join(root, "..")
  const names = [
    "reference/check-combobox-grid.mjs",
    "reference/combobox-grid.html",
    "reference/combobox-grid.tsx",
  ]
  const sources = Object.fromEntries(await Promise.all(names.map(async name => [
    name, createHash("sha256").update(await fs.readFile(path.join(project, name))).digest("hex"),
  ])))
  const profiles = reports.map(({ rows, direction, loop, states }) => ({
    rows, direction, loop,
    steps: states.slice(4, -1).map(({ stage, active, events }) => ({
      stage, active, highlights: events
        .filter(([event, , reason]) => event === "highlight" && reason === "keyboard")
        .map(([, value]) => value),
    })),
  }))
  const fixture = path.join(project, "tests/fixtures/combobox-grid-browser.json")
  if (process.argv.includes("--write")) {
    await fs.writeFile(fixture, JSON.stringify({ profiles, sources }, null, 2) + "\n")
  } else {
    assert.deepEqual({ profiles, sources }, JSON.parse(await fs.readFile(fixture, "utf8")))
  }
} finally {
  await browser?.close()
  await server.close()
}
