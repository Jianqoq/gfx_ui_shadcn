import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-space"),
  optimizeDeps: { entries: [path.join(root, "combobox-space.html")] },
  server: { port: 4354, strictPort: true, hmr: { overlay: false } },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 340, height: 240 } })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const kind of ["default", "callback", "horizontal"]) {
    await page.goto("http://127.0.0.1:4354/combobox-space.html?" + new URLSearchParams({ style, kind }))
    const editor = page.getByTestId("editor")
    const popup = page.getByTestId("popup")
    await editor.waitFor()
    await page.evaluate(() => document.fonts.ready)
    const phases = []
    const original = await popup.elementHandle()
    for (const phase of ["initial", "filtered", "reopened"]) {
      if (phase === "filtered") await editor.fill("Blueberry")
      if (phase === "reopened") {
        await page.evaluate(() => window.setComboSpaceOpen(false))
        await popup.waitFor({ state: "detached" })
        await page.evaluate(() => window.setComboSpaceOpen(true))
      }
      const rows = phase === "initial" ? 19 : 1
      try {
        await page.waitForFunction(rows => document.querySelectorAll('[data-testid="list"] [role="option"]').length === rows, rows, {timeout: 7000})
      } catch (error) {
        const state = await page.evaluate(() => ({
          value: document.querySelector('[data-testid="editor"]')?.value,
          rows: [...document.querySelectorAll('[data-testid="list"] [role="option"]')].map(row => row.textContent),
        }))
        throw new Error(JSON.stringify({style, kind, phase, state}), {cause: error})
      }
      const reading = await popup.evaluate(async (popup, { original, phase, kind }) => {
        if (phase !== "reopened" && popup !== original) throw new Error("Filtering replaced the mounted popup")
        const positioner = popup.parentElement
        const list = popup.querySelector('[data-testid="list"]')
        const group = document.querySelector('[data-slot="input-group"]')
        const anchor = document.querySelector(kind === "horizontal" ? '[data-testid="anchor-shell"]' : '[data-testid="editor"]')
        const box = node => {
          const { x, y, width, height } = node.getBoundingClientRect()
          return [x, y, width, height]
        }
        let previous
        for (let frame = 0; frame < 40; frame++) {
          await new Promise(requestAnimationFrame)
          const read = {
            group: box(group), anchor: box(anchor), popup: box(positioner), list: box(list), rows: list.children.length,
            scrollHeight: list.scrollHeight, side: positioner.dataset.side, align: positioner.dataset.align,
            available: ["width", "height"].map(axis => parseFloat(positioner.style.getPropertyValue("--available-" + axis))),
          }
          const serialized = JSON.stringify(read)
          if (read.available.every(Number.isFinite) && previous === serialized) return read
          previous = serialized
        }
        throw new Error("Combobox positioning did not settle")
      }, { original, phase, kind })
      phases.push({ phase, ...reading })
    }
    assert.ok(phases[0].scrollHeight > phases[0].list[3], "Initial list should scroll")
    assert.ok(phases[1].list[3] < phases[0].list[3], "Filtered list should shorten")
    if (kind !== "horizontal") assert.deepEqual(phases.map(phase => phase.side), ["top", "top", "bottom"])
    else assert.deepEqual(phases.map(phase => phase.side), ["left", "left", "left"])
    profiles.push({ style, kind, phases })
  }
  const lines = profiles.flatMap(({ phases, ...profile }) => [
    "  " + JSON.stringify(profile).slice(0, -1) + ',"phases":[',
    ...phases.map((phase, index) => "    " + JSON.stringify(phase) + (index < phases.length - 1 ? "," : "")),
    "  ]},",
  ])
  lines[lines.length - 1] = "  ]}"
  const json = ["[", ...lines, "]", ""].join("\n")
  const fixture = path.join(root, "../tests/fixtures/combobox-space-browser.json")
  if (process.argv.includes("--write")) await fs.writeFile(fixture, json)
  else assert.deepEqual(JSON.parse(json), JSON.parse(await fs.readFile(fixture, "utf8")))
  console.log(`Official Combobox space: ${profiles.length} profiles and ${profiles.length * 3} placements`)
} finally {
  await browser?.close()
  await server.close()
}
