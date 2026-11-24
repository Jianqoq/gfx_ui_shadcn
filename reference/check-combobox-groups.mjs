import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-groups"),
  optimizeDeps: { entries: [path.join(root, "combobox-groups.html")] },
  server: { port: 4356, strictPort: true, hmr: { overlay: false } },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 480, height: 420 } })
  const profiles = []
  const stages = [
    ["initial", ["stocks", null, "assets"]],
    ["rename", ["equities", null, "assets"]],
    ["remove", [null, null, "assets"]],
    ["move", [null, "stocks", "assets"]],
    ["restore", ["stocks", null, "assets"]],
  ]
  for (const style of ["nova", "vega"]) {
    await page.goto("http://127.0.0.1:4356/combobox-groups.html?style=" + style)
    await page.getByTestId("nested").waitFor()
    await page.evaluate(() => document.fonts.ready)
    const states = []
    for (const [stage, expected] of stages) {
      await page.evaluate(stage => window.setComboboxGroupStage(stage), stage)
      await page.waitForFunction(expected => {
        const groups = [...document.querySelectorAll('[role="group"][data-slot="combobox-group"]')]
        return groups.length === expected.length
          && groups.every((group, i) => group.getAttribute("aria-labelledby") === expected[i])
      }, expected, {timeout: 8000})
      const state = await page.evaluate(stage => ({
        stage,
        groups: [...document.querySelectorAll('[role="group"][data-slot="combobox-group"]')].map(group => {
          const id = group.getAttribute("aria-labelledby")
          const label = id == null ? null : document.getElementById(id)
          const props = label && getComputedStyle(label)
          return {
            name: group.dataset.testid,
            parent: group.parentElement.closest('[role="group"][data-slot="combobox-group"]')?.dataset.testid ?? null,
            label: label?.textContent ?? null,
            option: [...group.querySelectorAll('[role="option"]')]
              .find(option => option.closest('[role="group"][data-slot="combobox-group"]') === group)?.textContent ?? null,
            height: label?.getBoundingClientRect().height ?? null,
            padding: props ? [props.paddingTop, props.paddingRight, props.paddingBottom, props.paddingLeft] : null,
            font: props ? [props.fontSize, props.lineHeight, props.fontWeight] : null,
          }
        }),
      }), stage)
      assert.deepEqual(state.groups.map(group => group.parent), [null, null, "second"])
      assert.deepEqual(state.groups.map(group => group.option), ["AAPL", null, "BTCUSDT"])
      states.push(state)
    }
    profiles.push({ style, states })
  }
  const lines = profiles.flatMap(({ style, states }) => [
    '  {"style":' + JSON.stringify(style) + ',"states":[',
    ...states.map((state, index) => "    " + JSON.stringify(state) + (index < states.length - 1 ? "," : "")),
    "  ]},",
  ])
  lines[lines.length - 1] = "  ]}"
  const json = ["[", ...lines, "]", ""].join("\n")
  const fixture = path.join(root, "../tests/fixtures/combobox-groups-browser.json")
  if (process.argv.includes("--write")) await fs.writeFile(fixture, json)
  else assert.deepEqual(JSON.parse(json), JSON.parse(await fs.readFile(fixture, "utf8")))
  console.log("Official Combobox groups: 10 label lifecycle states")
} finally {
  await browser?.close()
  await server.close()
}
