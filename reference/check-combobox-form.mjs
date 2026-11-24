import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-form"),
  optimizeDeps: { entries: [path.join(root, "combobox-form.html")] },
  server: { port: 4357, strictPort: true, hmr: { overlay: false } },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 480, height: 420 } })
  const profiles = []
  const extended = process.argv.includes("--submit")
  const kinds = extended ? ["keyboard", "cancelled", "cancelled-empty", "manual"] : ["single", "empty", "multiple", "controlled"]
  for (const kind of kinds) {
    await page.goto("http://127.0.0.1:4357/combobox-form.html?kind=" + kind)
    const editor = page.getByTestId("editor")
    await editor.waitFor()
    const steps = []
    const record = async action => {
      const state = await page.evaluate(async () => {
        for (let frame = 0; frame < 3; frame++) await new Promise(requestAnimationFrame)
        const form = document.querySelector("form")
        const editor = document.querySelector('[data-testid="editor"]')
        const inputs = [...form.elements]
          .filter(element => element instanceof HTMLInputElement && element !== editor && element.name !== "notes")
          .map(input => ({
            type: input.type, name: input.name, value: input.value, required: input.required,
            disabled: input.matches(":disabled"), willValidate: input.willValidate,
            valueMissing: input.validity.valueMissing,
          }))
        return {
          entries: [...new FormData(form)],
          editor: editor.value,
          inputs,
          events: window.readComboboxFormEvents(),
        }
      })
      steps.push({ action, ...state })
    }
    await record("initial")
    await page.getByRole("textbox", { name: "Notes" }).press("Enter")
    await record("implicit")
    await editor.press("ArrowDown")
    if (kind === "keyboard") {
      for (let count = 0; count < 3; count++) {
        const label = await editor.evaluate(input => document.getElementById(input.getAttribute("aria-activedescendant"))?.textContent)
        if (label === "Banana") break
        await editor.press("ArrowDown")
      }
      await editor.press("Enter")
    } else {
      await page.getByRole("option", { name: "Banana" }).click()
    }
    await record("select")
    await page.evaluate(() => document.querySelector("form").reset())
    await record("reset")
    await page.evaluate(() => window.setComboboxFormDisabled(true))
    await page.waitForFunction(() => document.querySelector("fieldset").disabled)
    await record("fieldset")
    const value = kind === "cancelled" ? "wire:Apple" : kind === "cancelled-empty" ? "" : "wire:Banana"
    const submits = kind !== "manual" && kind !== "cancelled-empty"
    const events = submits ? ["value", "submit"] : ["value"]
    assert.ok(steps[2].entries.some(([name, entry]) => name === "fruit" && entry === value))
    assert.deepEqual(steps[1].events, [])
    assert.deepEqual(steps[2].events.map(event => event.type), events)
    if (submits) assert.deepEqual(steps[2].events[1].data, steps[2].entries)
    assert.deepEqual(steps[3].entries, steps[2].entries)
    assert.deepEqual(steps[3].events.map(event => event.type), [...events, "reset"])
    assert.equal(steps[0].inputs.some(input => input.valueMissing), ["empty", "cancelled-empty"].includes(kind))
    assert.ok(steps[4].entries.every(([name]) => name !== "fruit"))
    profiles.push({ kind, steps })
  }
  const lines = profiles.flatMap(({ kind, steps }) => [
    '  {"kind":' + JSON.stringify(kind) + ',"steps":[',
    ...steps.map((step, i) => "    " + JSON.stringify(step) + (i < steps.length - 1 ? "," : "")),
    "  ]},",
  ])
  lines[lines.length - 1] = "  ]}"
  const json = ["[", ...lines, "]", ""].join("\n")
  const fixture = path.join(root, extended ? "../tests/fixtures/combobox-submit-browser.json" : "../tests/fixtures/combobox-form-browser.json")
  if (process.argv.includes("--write")) await fs.writeFile(fixture, json)
  else assert.deepEqual(JSON.parse(json), JSON.parse(await fs.readFile(fixture, "utf8")))
  console.log(extended ? "Official Combobox explicit submit: 20 keyboard and cancellation states" : "Official Combobox forms: 20 field, submit and reset states")
} finally {
  await browser?.close()
  await server.close()
}
