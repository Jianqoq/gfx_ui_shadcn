import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-anchored-offsets"),
  optimizeDeps: { entries: [path.join(root, "anchored-offsets.html")] },
  server: { port: 4352, strictPort: true },
})
const fixture = path.join(root, "../tests/fixtures/anchored-offsets-browser.json")
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 328, height: 234 } })
  const profiles = []
  for (const kind of ["tooltip", "popover"]) {
    for (const dir of ["ltr", "rtl"]) {
      for (const [side, align] of [["top", "start"], ["bottom", "center"], ["inline-start", "start"]]) {
        await page.goto("http://127.0.0.1:4352/anchored-offsets.html?" + new URLSearchParams({ kind, dir, side, align }))
        const trigger = page.getByTestId("offset-trigger")
        const popup = page.getByTestId("offset-popup")
        await trigger.waitFor()
        if (kind === "tooltip") await page.keyboard.press("Tab")
        else await trigger.click()
        await popup.waitFor()
        await page.evaluate(() => document.fonts.ready)
        const phases = []
        const original = await popup.elementHandle()
        for (const phase of [0, 1, 2]) {
          if (phase > 0) {
            await page.evaluate(phase => {
              for (const key of Object.keys(window.offsetTrace)) delete window.offsetTrace[key]
              window.setOffsetPhase(phase)
            }, phase)
          }
          await page.locator(`[data-phase="${phase}"]`).waitFor({ state: "attached" })
          const reading = await popup.evaluate(async (popup, original) => {
            if (popup !== original) throw new Error("Popup unexpectedly remounted")
            const positioner = popup.parentElement
            const trigger = document.querySelector('[data-testid="offset-trigger"]')
            const rect = element => {
              const { x, y, width, height } = element.getBoundingClientRect()
              return [x, y, width, height]
            }
            const read = () => ({
              position: rect(positioner),
              data: Object.values(window.offsetTrace).sort((a, b) => JSON.stringify(a).localeCompare(JSON.stringify(b))),
              anchor: rect(trigger),
              side: positioner.dataset.side,
              align: positioner.dataset.align,
              origin: positioner.style.getPropertyValue("--transform-origin"),
            })
            let previous
            for (let frame = 0; frame < 12; frame++) {
              await new Promise(requestAnimationFrame)
              const value = read()
              const snapshot = JSON.stringify(value)
              if (value.data.length > 0 && snapshot === previous) return value
              previous = snapshot
            }
            throw new Error("Positioner did not settle")
          }, original)
          assert.ok(reading.data.some(({ axis, data }) => axis === "side" && data.side === reading.side && data.align === reading.align
            && data.anchor.width === reading.anchor[2] && data.anchor.height === reading.anchor[3]
            && data.positioner.width === reading.position[2] && data.positioner.height === reading.position[3]))
          assert.ok(reading.data.some(({ axis, data }) => axis === "align" && data.side === reading.side && data.align === reading.align))
          phases.push({ phase, ...reading })
        }
        assert.notEqual(phases[0].side, phases[side === "bottom" ? 2 : 1].side)
        profiles.push({ kind, dir, side, align, phases })
      }
    }
  }
  const lines = profiles.flatMap(({ phases, ...profile }) => [
    "  " + JSON.stringify(profile).slice(0, -1) + ',"phases":[',
    ...phases.map((phase, index) => "    " + JSON.stringify(phase) + (index < phases.length - 1 ? "," : "")),
    "  ]},",
  ])
  lines[lines.length - 1] = "  ]}"
  const json = ["[", ...lines, "]", ""].join("\n")
  if (process.argv.includes("--write")) await fs.writeFile(fixture, json)
  else assert.deepEqual(JSON.parse(json), JSON.parse(await fs.readFile(fixture, "utf8")))
  console.log(`Official offset callbacks: ${profiles.length} profiles, ${profiles.length * 3} placements`)
} finally {
  await browser?.close()
  await server.close()
}
