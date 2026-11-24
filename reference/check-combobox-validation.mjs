import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-validation"),
  optimizeDeps: { entries: [path.join(root, "combobox-validation.html")] },
  server: { port: 4360, strictPort: true, hmr: { overlay: false } },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 480, height: 420 } })
  const profiles = []
  const kinds = ["external", "external-multiple", "external-selected", "external-notes-first",
    "portal", "portal-open", "portal-open-no-disclosure", "portal-notes-first", "portal-fieldset", "portal-disabled", "portal-readonly"]
  for (const kind of kinds) {
    const states = []
    for (const action of ["check", "report", "submit"]) {
      await page.goto("http://127.0.0.1:4360/combobox-validation.html?kind=" + kind)
      await page.getByTestId("sentinel").focus()
      if (kind.startsWith("portal-open")) {
        await page.getByTestId("trigger").click()
        await page.getByTestId("editor").waitFor()
      }
      states.push(await page.evaluate(async action => {
        const before = document.activeElement?.getAttribute("data-testid")
        const result = window.comboboxValidationRun(action)
        for (let frame = 0; frame < 3; frame++) await new Promise(requestAnimationFrame)
        return {
          action, before, result,
          after: document.activeElement?.getAttribute("data-testid"),
          focusedElement: {
            tag: document.activeElement?.tagName,
            role: document.activeElement?.getAttribute("role"),
            type: document.activeElement?.getAttribute("type"),
            name: document.activeElement?.getAttribute("name"),
            slot: document.activeElement?.getAttribute("data-slot"),
            ariaHidden: document.activeElement?.getAttribute("aria-hidden"),
          },
          expanded: !!document.querySelector('[data-slot="combobox-content"]'),
          events: window.comboboxValidationEvents(),
        }
      }, action))
    }
    profiles.push({ kind, states })
  }
  const fixture = path.join(root, "../tests/fixtures/combobox-validation-browser.json")
  if (process.argv.includes("--write")) await fs.writeFile(fixture, JSON.stringify(profiles, null, 2) + "\n")
  else assert.deepEqual(profiles, JSON.parse(await fs.readFile(fixture, "utf8")))
  console.log("Official Combobox validation: " + profiles.reduce((sum, p) => sum + p.states.length, 0) + " check, report and submit states")
} finally {
  await browser?.close()
  await server.close()
}
