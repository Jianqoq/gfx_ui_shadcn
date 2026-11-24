import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-autofill"),
  optimizeDeps: { entries: [path.join(root, "combobox-autofill.html")] },
  server: { port: 4362, strictPort: true, hmr: { overlay: false } },
})
const cases = [
  ["wire", "SKU-B"], ["label", "DISPLAY BETA"], ["rendered", "RENDERED TWO"],
  ["serialized-before-rendered", "SKU-A"], ["static-wire", "SKU-B"], ["static-rendered", "rendered TWO"],
  ["multiple", "SKU-B"], ["readonly", "SKU-B"], ["disabled", "SKU-B"],
  ["cancelled", "SKU-B"], ["controlled", "SKU-B"], ["controlled-stale", "SKU-B"],
  ["missing", "not found"], ["space-sensitive", " SKU-B "], ["prevented", "SKU-B"],
  ["filtered", "SKU-B"], ["limit", "SKU-B"], ["greek-lowercase", "ος"], ["disabled-option", "SKU-B"],
]
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 480, height: 420 } })
  const profiles = []
  for (const [kind, payload] of cases) {
    await page.goto("http://127.0.0.1:4362/combobox-autofill.html?kind=" + kind)
    const hidden = page.locator('input[autocomplete="country"]')
    await hidden.waitFor({ state: "attached" })
    if (kind === "filtered") await page.getByTestId("editor").fill("Display Alpha")
    if (kind === "disabled-option") await page.getByTestId("editor").click()
    const result = await hidden.evaluate(async (target, { kind, payload }) => {
      const log = window.comboboxAutofillEvents()
      const before = log.length
      const nativeSet = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set
      nativeSet.call(target, payload)
      const event = new InputEvent("input", {
        data: payload, inputType: "insertReplacementText", bubbles: true, cancelable: true,
      })
      if (kind === "prevented") event.preventDefault()
      target.dispatchEvent(event)
      for (let frame = 0; frame < 3; frame++) await new Promise(requestAnimationFrame)
      return {
        editor: document.querySelector('[data-testid="editor"]').value,
        expanded: document.querySelector('[data-testid="editor"]').getAttribute("aria-expanded") === "true",
        listMounted: document.querySelector('[data-slot="combobox-list"]') != null,
        events: log.slice(before),
      }
    }, { kind, payload })
    profiles.push({ kind, payload, ...result })
  }
  assert.deepEqual(profiles[0].events, [
    { type: "selection", value: "B", reason: "none" },
    { type: "query", value: "Display Beta", reason: "none" },
  ], "the explicit replacement event reached the selection handler and editor")
  const fixture = path.join(root, "../tests/fixtures/combobox-autofill-browser.json")
  const data = "[\n" + profiles.map(profile => "  " + JSON.stringify(profile)).join(",\n") + "\n]\n"
  if (process.argv.includes("--write")) await fs.writeFile(fixture, data)
  else assert.deepEqual(profiles, JSON.parse(await fs.readFile(fixture, "utf8")))
  console.log("Official Combobox autofill: " + profiles.length + " hidden-input replacement states")
} finally {
  await browser?.close()
  await server.close()
}
