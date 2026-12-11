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
  root,
  configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["select-null-value.html"] },
  server: { host: "127.0.0.1", port: 4335, strictPort: true, watch: null, ws: false },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  const modes = ["declared", "mounted", "empty-wire", "multiple", "multiple-mounted"]
  for (const style of ["nova", "vega"]) for (const mode of modes) for (const aligned of [false, true]) {
    const multiple = mode.startsWith("multiple")
    const page = await browser.newPage({ viewport: { width: 520, height: 410 } })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const url = new URL("http://127.0.0.1:4335/select-null-value.html")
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
      assert.deepEqual(errors, [], `${style}/${mode}/${aligned}/${phase}`)
      phases[phase] = await page.getByTestId("form").evaluate(form => {
        const find = name => form.querySelector(`[data-testid="${name}"]`)
        const open = find("trigger").getAttribute("aria-expanded") === "true"
        const options = open ? [...document.querySelectorAll("[role=option]")] : []
        const focused = document.activeElement
        const internalInput = form.querySelector("input:not([type=hidden])")
        return {
          ...JSON.parse(find("metadata").textContent),
          open,
          placeholder: find("trigger").hasAttribute("data-placeholder"),
          focused: focused?.getAttribute("data-testid") ?? (focused?.getAttribute("role") === "listbox" ? "list" : null),
          selected: options.filter(item => item.getAttribute("aria-selected") === "true").map(item => item.dataset.testid),
          order: options.map(item => item.dataset.testid),
          display: find("value").textContent,
          submitted: [...new FormData(form).getAll("choice")],
          valueMissing: internalInput.validity.valueMissing,
        }
      })
    }
    async function command(name) {
      await page.evaluate(name => window.dispatchEvent(new CustomEvent("select-null-command", { detail: name })), name)
      await sample(name)
    }
    async function keys(phase, ...sequence) {
      for (const key of sequence) await page.keyboard.press(key)
      await sample(phase)
    }
    await trigger.focus()
    await sample("initial")
    await keys("open", "ArrowDown")
    assert.deepEqual(phases.open.selected, multiple ? [] : ["null"])
    assert.equal(phases.open.focused, multiple ? "a" : "null")
    if (multiple) {
      await keys("choose-null", "ArrowDown", "Enter")
      assert.deepEqual(phases["choose-null"].value, [null])
      assert.deepEqual(phases["choose-null"].submitted, [""])
      assert.equal(phases["choose-null"].valueMissing, false)
      await keys("choose-a", "Home", "Enter")
      await command("publish-null")
      await command("null-first")
      await keys("toggle-null", "End", "Home", "Enter")
      assert.deepEqual(phases["toggle-null"].value, ["a"], JSON.stringify({ style, mode, aligned, phases }))
      await keys("restore-null", "Home", "Enter")
      await command("remove-null")
      assert.deepEqual(phases["remove-null"].value, ["a"])
    } else {
      await keys("choose-a", "Home", "Enter")
      await keys("reopen-a", "ArrowDown")
      await keys("choose-null", "ArrowDown", "Enter")
      assert.equal(phases["choose-null"].value, null)
      assert.deepEqual(phases["choose-null"].submitted, [""])
      assert.equal(phases["choose-null"].valueMissing, true)
      await keys("reopen-null", "ArrowDown")
      await command("null-first")
      await keys("choose-b", "End", "Enter")
      await keys("reopen-b", "ArrowDown")
      await command("publish-null")
      await command("remove-null")
    }
    reports.push({ style, mode, aligned, phases })
    await page.close()
  }
  const files = [
    "upstream/base/select.tsx",
    "reference/node_modules/@base-ui/react/internals/itemEquality.mjs",
    "reference/node_modules/@base-ui/react/internals/resolveValueLabel.mjs",
    "reference/node_modules/@base-ui/react/select/root/SelectRoot.mjs",
    "reference/node_modules/@base-ui/react/select/value/SelectValue.mjs",
    "reference/node_modules/@base-ui/react/select/item/SelectItem.mjs",
    "reference/node_modules/@base-ui/react/select/positioner/SelectPositioner.mjs",
    "reference/select-null-value.html", "reference/select-null-value.tsx", "reference/capture-select-null-value.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-null-value-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(reports.length, "official Select null-value profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
