import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-scroll"),
  optimizeDeps: { entries: [path.join(root, "combobox-space.html")] },
  server: { port: 4355, strictPort: true, hmr: { overlay: false } },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 340, height: 240 } })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const kind of ["keyboard", "selected"]) {
    await page.goto("http://127.0.0.1:4355/combobox-space.html?" + new URLSearchParams({ style, kind }))
    const editor = page.getByTestId("editor")
    const list = page.getByTestId("list")
    await editor.waitFor()
    await page.evaluate(() => document.fonts.ready)
    const steps = []
    const record = async action => {
      const state = await list.evaluate(async list => {
        let previous
        let settled = 0
        for (let frame = 0; frame < 40; frame++) {
          await new Promise(requestAnimationFrame)
          const editor = document.querySelector('[data-testid="editor"]')
          const id = editor.getAttribute("aria-activedescendant")
          const option = id ? document.getElementById(id) : null
          const bounds = list.getBoundingClientRect()
          const optionBounds = option?.getBoundingClientRect()
          const state = {
            active: option?.textContent ?? null,
            highlighted: list.querySelector("[data-highlighted]")?.textContent ?? null,
            offset: list.scrollTop,
            maximum: list.scrollHeight - list.clientHeight,
            height: list.clientHeight,
            top: optionBounds ? optionBounds.top - bounds.top + list.scrollTop : null,
            row: optionBounds?.height ?? null,
            padding: parseFloat(getComputedStyle(list).scrollPaddingTop),
            editorFocused: document.activeElement === editor,
          }
          const serialized = JSON.stringify(state)
          settled = serialized === previous ? settled + 1 : 0
          if (settled === 3) return state
          previous = serialized
        }
        throw new Error("Combobox scroll did not settle")
      })
      assert.equal(state.active, state.highlighted)
      assert.equal(state.editorFocused, true)
      steps.push({ action, ...state })
    }
    if (kind === "selected") {
      await page.getByRole("button").click()
      await record("trigger")
      assert.equal(steps[0].active, "Fruit 18")
      assert.ok(steps[0].offset > 0)
    } else {
      await editor.press("ArrowUp")
      await record("open-up")
      for (let index = 0; index < 5; index++) {
        await editor.press("ArrowUp")
        await record("up")
      }
      await editor.press("ArrowDown")
      await record("down")
      const edge = await list.evaluate(list => {
        const { top, bottom, left, width } = list.getBoundingClientRect()
        for (const option of list.querySelectorAll('[role="option"]')) {
          const bounds = option.getBoundingClientRect()
          if (bounds.top < top && bounds.bottom > top + 2 && bounds.bottom < bottom) {
            return { x: left + width / 2, y: (top + bounds.bottom) / 2, text: option.textContent }
          }
        }
        throw new Error("Expected a partially visible option at the top")
      })
      await page.mouse.move(edge.x, edge.y)
      await record("hover")
      assert.equal(steps.at(-1).active, edge.text)
      assert.equal(steps.at(-1).offset, steps.at(-2).offset)
      await editor.press("ArrowUp")
      await record("up")
      await editor.fill("Blueberry")
      await editor.press("ArrowDown")
      await record("search-down")
      assert.equal(steps[0].active, "Fruit 18")
      assert.ok(steps[0].offset > 0)
      assert.equal(steps.at(-1).active, "Blueberry")
      assert.equal(steps.at(-1).offset, 0)
    }
    profiles.push({ style, kind, steps })
  }
  const lines = profiles.flatMap(({ steps, ...profile }) => [
    "  " + JSON.stringify(profile).slice(0, -1) + ',"steps":[',
    ...steps.map((step, index) => "    " + JSON.stringify(step) + (index < steps.length - 1 ? "," : "")),
    "  ]},",
  ])
  lines[lines.length - 1] = "  ]}"
  const json = ["[", ...lines, "]", ""].join("\n")
  const fixture = path.join(root, "../tests/fixtures/combobox-scroll-browser.json")
  if (process.argv.includes("--write")) await fs.writeFile(fixture, json)
  else assert.deepEqual(JSON.parse(json), JSON.parse(await fs.readFile(fixture, "utf8")))
  console.log("Official Combobox scroll: " + profiles.reduce((count, profile) => count + profile.steps.length, 0) + " keyboard and pointer states")
} finally {
  await browser?.close()
  await server.close()
}
