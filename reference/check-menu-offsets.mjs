import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-menu-offsets"),
  optimizeDeps: { entries: [path.join(root, "menu-offsets.html")] },
  server: { port: 4353, strictPort: true, hmr: { overlay: false } },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 328, height: 234 } })
  const profiles = []
  for (const kind of ["dropdown", "submenu", "context", "menubar"]) for (const dir of ["ltr", "rtl"]) {
    await page.goto("http://127.0.0.1:4353/menu-offsets.html?" + new URLSearchParams({ kind, dir }))
    const trigger = page.getByTestId("open-menu")
    const menu = page.getByTestId("measured-menu")
    await trigger.waitFor()
    await page.evaluate(() => document.fonts.ready)
    if (kind === "context") await trigger.click({ button: "right", position: { x: 20, y: 14 } })
    else await trigger.click()
    if (kind === "submenu") {
      await page.getByTestId("open-child").focus()
      await page.keyboard.press(dir === "rtl" ? "ArrowLeft" : "ArrowRight")
    }
    await menu.waitFor()
    const original = await menu.elementHandle()
    const phases = []
    for (const phase of [0, 1, 2]) {
      if (phase) await page.evaluate(phase => {
        window.menuOffsetTrace.clear()
        window.setMenuOffsetPhase(phase)
      }, phase)
      await page.locator(`[data-phase="${phase}"]`).waitFor({ state: "attached" })
      const facts = await menu.evaluate(async (popup, original) => {
        if (popup !== original) throw new Error("Menu was rebuilt")
        const positioner = popup.parentElement
        const body = popup.querySelector('[data-testid="offset-body"]')
        const box = (node) => {
          const { x, y, width, height } = node.getBoundingClientRect()
          return [x, y, width, height]
        }
        let previous
        for (let frame = 0; frame < 40; frame++) {
          await new Promise(requestAnimationFrame)
          const { side, align } = positioner.dataset
          const popupBox = box(positioner)
          const bodyBox = box(body)
          const trigger = document.querySelector('[data-testid="open-child"]') ?? document.querySelector('[data-testid="open-menu"]')
          const triggerBox = box(trigger)
          const anchor = popup.dataset.slot === "context-menu-content"
            ? [triggerBox[0] + 20, triggerBox[1] + 14, 0, 0] : triggerBox
          const phase = Number(document.querySelector("[data-phase]").dataset.phase)
          const latest = [...window.menuOffsetTrace.values()].filter(entry => entry.phase === phase && entry.side === side && entry.align === align && Math.abs(entry.positioner.height - popupBox[3]) <= 1)
          const data = ["side", "align"].map(axis => latest.findLast(entry => entry.axis === axis))
          const reading = { side, align, anchor, popup: popupBox, body: bodyBox, data,
            availableHeight: parseFloat(positioner.style.getPropertyValue("--available-height")),
          }
          const serialized = JSON.stringify(reading)
          if (data.every(Boolean) && previous === serialized && Number.isFinite(reading.availableHeight)) return reading
          previous = serialized
        }
        throw new Error("Menu positioning did not settle: " + location.search + " " + document.querySelector("[data-phase]").dataset.phase + " " + previous + " " + JSON.stringify([...window.menuOffsetTrace.values()].slice(-6)))
      }, original)
      phases.push({ phase, ...facts })
    }
    assert.ok(phases[1].body[3] > phases[1].popup[3], kind + " should scroll")
    assert.ok(phases[2].popup[3] < phases[1].popup[3], kind + " should shrink")
    profiles.push({ kind, dir, phases })
  }
  const lines = profiles.flatMap(({ phases, ...profile }) => [
    "  " + JSON.stringify(profile).slice(0, -1) + ',"phases":[',
    ...phases.map((phase, index) => "    " + JSON.stringify(phase) + (index < phases.length - 1 ? "," : "")),
    "  ]},",
  ])
  lines[lines.length - 1] = "  ]}"
  const json = ["[", ...lines, "]", ""].join("\n")
  const fixture = path.join(root, "../tests/fixtures/menu-offsets-browser.json")
  if (process.argv.includes("--write")) await fs.writeFile(fixture, json)
  else assert.deepEqual(JSON.parse(json), JSON.parse(await fs.readFile(fixture, "utf8")))
  console.log(`Official menu offsets: ${profiles.length} profiles, ${profiles.length * 3} placements`)
} finally {
  await browser?.close()
  await server.close()
}
