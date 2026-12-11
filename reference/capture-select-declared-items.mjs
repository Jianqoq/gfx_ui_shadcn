import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["select-declared-items.html"] },
  server: { host: "127.0.0.1", port: 4336, strictPort: true, watch: null, ws: false },
})
const initialLabels = {
  bare: "a", flat: "Catalog alpha", record: "Catalog alpha", grouped: "Catalog alpha",
  comparison: "A", formatter: "Formatted A", multiple: "Catalog bravo, Catalog alpha", nullable: "No preference",
}
const renamedLabels = {
  bare: "a", flat: "", record: "", grouped: "", comparison: "A",
  formatter: "Formatted A", multiple: "Renamed bravo, ", nullable: "Automatic",
}
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of Object.keys(initialLabels)) for (const aligned of [false, true]) {
    const page = await browser.newPage({ viewport: { width: 520, height: 410 } })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const url = new URL("http://127.0.0.1:4336/select-declared-items.html")
    url.searchParams.set("style", style)
    url.searchParams.set("mode", mode)
    if (aligned) url.searchParams.set("aligned", "")
    await page.goto(url.toString())
    await page.addStyleTag({ content: "* { transition-duration: 0s !important; animation-duration: 0s !important; }" })
    await page.evaluate(() => document.fonts.ready)
    const trigger = page.getByTestId("trigger")
    const phases = {}
    async function sample(phase) {
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
      assert.deepEqual(errors, [], [style, mode, aligned, phase].join("/"))
      phases[phase] = await page.getByTestId("form").evaluate(form => {
        const find = name => form.querySelector('[data-testid="' + name + '"]')
        const open = find("trigger").getAttribute("aria-expanded") === "true"
        const options = open ? [...document.querySelectorAll("[role=option]")] : []
        const focused = document.activeElement
        return {
          ...JSON.parse(find("metadata").textContent),
          open,
          placeholder: find("value").hasAttribute("data-placeholder"),
          focused: focused?.getAttribute("data-testid") ?? (focused?.getAttribute("role") === "listbox" ? "list" : null),
          selected: options.filter(item => item.getAttribute("aria-selected") === "true").map(item => item.dataset.testid),
          order: options.map(item => item.dataset.testid),
          display: find("value").textContent,
          submitted: [...new FormData(form).getAll("choice")],
          valueMissing: form.querySelector("input:not([type=hidden])").validity.valueMissing,
        }
      })
    }
    async function command(name) {
      await page.evaluate(name => window.dispatchEvent(new CustomEvent("select-declared-command", { detail: name })), name)
      await sample(name)
    }
    async function keys(phase, ...keys) {
      for (const key of keys) await page.keyboard.press(key)
      await sample(phase)
    }
    await sample("initial")
    assert.equal(phases.initial.open, false)
    assert.equal(phases.initial.display, initialLabels[mode])
    await command("rename-closed")
    assert.equal(phases["rename-closed"].display, renamedLabels[mode])
    await trigger.focus()
    await keys("open", "ArrowDown")
    assert.equal(phases.open.display, renamedLabels[mode])
    assert.deepEqual(phases.open.selected, mode === "multiple" ? ["a", "b"] : [mode === "nullable" ? "null" : "a"])
    await command("remove-label")
    assert.deepEqual(phases["remove-label"].selected, phases.open.selected)
    assert.deepEqual(phases["remove-label"].events, [])
    await keys("choose-b", "End", "Enter")
    if (mode === "multiple") await keys("close", "Escape")
    await command("restore-labels")
    reports.push({ style, mode, aligned, phases })
    await page.close()
  }
  const files = [
    "upstream/base/select.tsx",
    "reference/node_modules/@base-ui/react/internals/resolveValueLabel.mjs",
    "reference/node_modules/@base-ui/react/select/root/SelectRoot.mjs",
    "reference/node_modules/@base-ui/react/select/value/SelectValue.mjs",
    "reference/select-declared-items.html", "reference/select-declared-items.tsx", "reference/capture-select-declared-items.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-declared-items-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(reports.length, "official Select declaration profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
