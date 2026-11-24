import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-implicit"),
  optimizeDeps: { entries: [path.join(root, "combobox-implicit.html")] },
  server: { port: 4358, strictPort: true, hmr: { overlay: false } },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 480, height: 420 } })
  const profiles = []
  for (const kind of ["external", "notes", "external-default", "disabled-first", "portal", "portal-explicit", "portal-default", "portal-explicit-default"]) {
    await page.goto("http://127.0.0.1:4358/combobox-implicit.html?kind=" + kind)
    const portal = kind.startsWith("portal")
    const editor = page.getByTestId("editor")
    const popup = page.locator('[data-slot="combobox-content"]')
    if (portal) await page.getByText("Choose fruit", { exact: true }).click({ timeout: 8000 })
    await editor.waitFor()
    const states = []
    const record = async action => {
      states.push(await page.evaluate(async action => {
        for (let frame = 0; frame < 3; frame++) await new Promise(requestAnimationFrame)
        const editor = document.querySelector('[data-testid="editor"]')
        const form = document.querySelector("form")
        return {
          action,
          open: document.querySelector('[data-slot="combobox-content"]') !== null,
          associated: editor?.form === form,
          active: editor?.getAttribute("aria-activedescendant") != null,
          textControls: [...form.elements].filter(element => element instanceof HTMLInputElement && element.type === "text").length,
          submissions: window.comboboxImplicitSubmissions(),
        }
      }, action))
    }
    await record("initial")
    await editor.press("Enter")
    await record("enter")
    if (!portal) {
      await editor.click()
      await popup.waitFor()
      await record("open")
      await editor.press("Enter")
      await record("enter-open")
      await editor.click()
      await popup.waitFor()
      for (let count = 0; count < 4; count++) {
        if ((await editor.getAttribute("aria-activedescendant")) == null) break
        await editor.press("ArrowDown")
      }
      await record("open-unhighlighted")
      assert.equal(states.at(-1).active, false, kind)
      await editor.press("Enter")
      await record("enter-unhighlighted")
    }
    assert.equal(states[0].active, false)
    profiles.push({ kind, states })
  }
  const lines = profiles.flatMap(({ kind, states }) => [
    '  {"kind":' + JSON.stringify(kind) + ',"states":[',
    ...states.map((state, i) => "    " + JSON.stringify(state) + (i < states.length - 1 ? "," : "")),
    "  ]},",
  ])
  lines[lines.length - 1] = "  ]}"
  const json = ["[", ...lines, "]", ""].join("\n")
  const fixture = path.join(root, "../tests/fixtures/combobox-implicit-browser.json")
  if (process.argv.includes("--write")) await fs.writeFile(fixture, json)
  else assert.deepEqual(JSON.parse(json), JSON.parse(await fs.readFile(fixture, "utf8")))
  console.log("Official Combobox implicit submission: 32 field and default-button states")
} finally {
  await browser?.close()
  await server.close()
}
