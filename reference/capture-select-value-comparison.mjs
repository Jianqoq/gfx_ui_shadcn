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
  optimizeDeps: { entries: ["select-value-comparison.html"] },
  server: { host: "127.0.0.1", port: 4334, strictPort: true, watch: null, ws: false },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const multiple of [false, true])
    for (const aligned of [false, true]) {
      const page = await browser.newPage({ viewport: { width: 520, height: 410 } })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      const url = new URL("http://127.0.0.1:4334/select-value-comparison.html")
      url.searchParams.set("style", style)
      if (multiple) url.searchParams.set("multiple", "")
      if (aligned) url.searchParams.set("aligned", "")
      await page.goto(url.toString())
      await page.addStyleTag({ content: "* { transition-duration: 0s !important; animation-duration: 0s !important; }" })
      await page.evaluate(() => document.fonts.ready)
      const trigger = page.getByTestId("trigger")
      const phases = {}
      async function sample(phase) {
        await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
        phases[phase] = await page.getByTestId("form").evaluate(form => {
          const find = name => form.querySelector("[data-testid=" + name + "]")
          const open = find("trigger").getAttribute("aria-expanded") === "true"
          const optionNodes = [...document.querySelectorAll("[role=option]")]
          const focused = document.activeElement
          return {
            ...JSON.parse(find("metadata").textContent),
            open,
            focused: focused?.getAttribute("data-testid") ?? (focused?.getAttribute("role") === "listbox" ? "list" : null),
            selected: open ? optionNodes.filter(item => item.getAttribute("aria-selected") === "true").map(item => item.dataset.testid) : [],
            order: open ? optionNodes.map(item => item.dataset.testid) : [],
            display: find("value").textContent,
            submitted: [...new FormData(form).getAll("comparison")],
          }
        })
      }
      async function command(name) {
        await page.evaluate(name => window.dispatchEvent(new CustomEvent("comparison-command", { detail: name })), name)
        await sample(name)
      }
      await trigger.focus()
      await sample("initial")
      await page.keyboard.press("ArrowDown")
      await page.getByTestId("b").waitFor()
      await sample("open")
      assert.deepEqual(phases.open.selected, multiple ? ["a", "b"] : ["b"])
      assert.equal(phases.open.focused, "b")
      if (multiple) await command("remove-unselected")
      await command("publish")
      assert.deepEqual(phases.publish.selected, multiple ? ["b", "c"] : ["c"])
      await command("reorder")
      await page.keyboard.press("End")
      if (!multiple) await page.keyboard.press("ArrowUp")
      await page.keyboard.press("Enter")
      await sample("choose-b")
      assert.deepEqual(phases["choose-b"].value, multiple ? [{ key: "c", item: false }] : { key: "b", item: true })
      if (multiple) {
        await page.keyboard.press("Home")
        await page.keyboard.press("Enter")
        await sample("choose-c")
        assert.deepEqual(phases["choose-c"].value, [])
      } else {
        await command("clear")
        assert.equal(phases.clear.value, null)
        await trigger.focus()
        await page.keyboard.press("ArrowDown")
        await page.getByTestId("c").waitFor()
        await sample("open-empty")
      }
      assert.deepEqual(errors, [])
      reports.push({ style, multiple, aligned, phases })
      await page.close()
    }
  const files = [
    "upstream/base/select.tsx",
    "reference/node_modules/@base-ui/react/internals/itemEquality.mjs",
    "reference/node_modules/@base-ui/react/select/root/SelectRoot.mjs",
    "reference/node_modules/@base-ui/react/select/item/SelectItem.mjs",
    "reference/node_modules/@base-ui/react/select/positioner/SelectPositioner.mjs",
    "reference/select-value-comparison.html", "reference/select-value-comparison.tsx",
    "reference/capture-select-value-comparison.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-value-comparison-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(reports.length, "official Select value comparison profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
