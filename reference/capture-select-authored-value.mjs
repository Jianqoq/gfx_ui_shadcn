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
  optimizeDeps: { entries: ["select-authored-value.html"] },
  server: { host: "127.0.0.1", port: 4337, strictPort: true, watch: null, ws: false },
})
const hints = { static: "Trading desk", text: "Pick a desk", rich: "Pick a desk", multiple: "Desk count 0", optional: "" }
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of Object.keys(hints)) for (const aligned of [false, true]) {
    const page = await browser.newPage({ viewport: { width: 520, height: 410 } })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const url = new URL("http://127.0.0.1:4337/select-authored-value.html")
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
        const query = name => '[data-testid="' + name + '"]'
        const find = name => form.querySelector(query(name))
        const trigger = find("trigger")
        const open = trigger.getAttribute("aria-expanded") === "true"
        const options = open ? [...document.querySelectorAll("[role=option]")] : []
        const popup = open ? document.querySelector(query("popup")) : null
        const focused = document.activeElement
        const value = find("value")
        const glyph = find("glyph")?.getBoundingClientRect()
        const caption = find("caption")?.getBoundingClientRect()
        return {
          ...JSON.parse(find("metadata").textContent),
          open,
          placeholder: value.hasAttribute("data-placeholder"),
          focused: focused?.getAttribute("data-testid") ?? (focused?.getAttribute("role") === "listbox" ? "list" : null),
          selected: options.filter(item => item.getAttribute("aria-selected") === "true").map(item => item.dataset.testid),
          display: value.textContent,
          submitted: [...new FormData(form).getAll("choice")],
          valueMissing: form.querySelector("input:not([type=hidden])").validity.valueMissing,
          overlapping: popup ? popup.getBoundingClientRect().top < trigger.getBoundingClientRect().bottom : null,
          authored: glyph ? {
            inset: glyph.left - value.getBoundingClientRect().left,
            gap: caption.left - glyph.right,
            glyphWidth: glyph.width,
          } : null,
        }
      })
    }
    async function command(name) {
      await page.evaluate(name => window.dispatchEvent(new CustomEvent("select-value-command", { detail: name })), name)
      await sample(name)
    }
    async function keys(phase, ...keys) {
      for (const key of keys) await page.keyboard.press(key)
      await sample(phase)
    }
    await trigger.focus()
    await sample("initial")
    assert.equal(phases.initial.display, hints[mode])
    assert.equal(phases.initial.placeholder, true)
    await command("publish-a")
    assert.equal(phases["publish-a"].placeholder, false)
    await keys("open", "ArrowDown")
    assert.equal(phases.open.focused, "a")
    await command("publish-b")
    assert.equal(phases["publish-b"].display, { static: "Trading desk", text: "Desk B", rich: "Desk B", multiple: "Desk count 1", optional: "Bravo" }[mode])
    await keys("choose-b", "End", "Enter")
    if (mode === "multiple") await keys("close", "Escape")
    await command("clear")
    await keys("reopen", "ArrowDown")
    await keys("dismiss", "Escape")
    await page.getByTestId(mode === "rich" || mode === "multiple" ? "glyph" : "trigger").click()
    await sample("pointer-open")
    await keys("pointer-dismiss", "Escape")
    reports.push({ style, mode, aligned, phases })
    await page.close()
  }
  const files = [
    "upstream/base/select.tsx",
    "reference/node_modules/@base-ui/react/select/value/SelectValue.mjs",
    "reference/node_modules/@base-ui/react/select/popup/SelectPopup.mjs",
    "reference/select-authored-value.html", "reference/select-authored-value.tsx", "reference/capture-select-authored-value.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-authored-value-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(reports.length, "official authored Select Value profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
