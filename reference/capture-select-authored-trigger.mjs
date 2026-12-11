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
  optimizeDeps: { entries: ["select-authored-trigger.html"] },
  server: { host: "127.0.0.1", port: 4338, strictPort: true, watch: null, ws: false },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const native of [true, false]) for (const aligned of [false, true]) {
    const page = await browser.newPage({ viewport: { width: 520, height: 410 } })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const url = new URL("http://127.0.0.1:4338/select-authored-trigger.html")
    url.searchParams.set("style", style)
    if (!native) url.searchParams.set("root", "custom")
    if (aligned) url.searchParams.set("aligned", "")
    await page.goto(url.toString())
    await page.addStyleTag({ content: "* { transition-duration: 0s !important; animation-duration: 0s !important; }" })
    await page.evaluate(() => document.fonts.ready)
    const trigger = page.getByTestId("trigger")
    const phases = {}
    async function sample(phase) {
      if (phase.includes("close")) {
        await page.getByTestId("popup").waitFor({ state: "hidden" })
      }
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
      assert.deepEqual(errors, [], [style, native, aligned, phase].join("/"))
      phases[phase] = await page.getByTestId("form").evaluate(form => {
        const query = name => '[data-testid="' + name + '"]'
        const find = name => form.querySelector(query(name))
        const trigger = find("trigger")
        const open = trigger.getAttribute("aria-expanded") === "true"
        const options = open ? [...document.querySelectorAll("[role=option]")] : []
        const focused = document.activeElement
        return {
          ...JSON.parse(find("metadata").textContent),
          open,
          overlapping: open ? document.querySelector(query("popup")).getBoundingClientRect().top < trigger.getBoundingClientRect().bottom : null,
          focused: focused?.getAttribute("data-testid") ?? (focused?.getAttribute("role") === "listbox" ? "list" : null),
          selected: options.filter(item => item.getAttribute("aria-selected") === "true").map(item => item.dataset.testid),
          submitted: [...new FormData(form).getAll("choice")],
          name: trigger.getAttribute("aria-label"),
          hasPopup: trigger.getAttribute("aria-haspopup"),
          controls: trigger.hasAttribute("aria-controls"),
          disabled: trigger.hasAttribute("disabled") || trigger.getAttribute("aria-disabled") === "true",
          nativeDisabled: trigger.hasAttribute("disabled"),
          readOnly: trigger.getAttribute("aria-readonly") === "true",
          side: trigger.getAttribute("data-popup-side"),
          projection: trigger.getAttribute("data-projection"),
          author: trigger.getAttribute("data-author"),
          width: trigger.getBoundingClientRect().width,
        }
      })
    }
    async function command(name) {
      await page.evaluate(name => window.dispatchEvent(new CustomEvent("select-trigger-command", { detail: name })), name)
      await sample(name)
    }
    async function keys(phase, ...keys) {
      for (const key of keys) await page.keyboard.press(key)
      await sample(phase)
    }
    async function click(phase) {
      const box = await page.getByTestId("charm").boundingBox()
      await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2)
      await sample(phase)
    }
    await trigger.focus()
    await sample("initial")
    await keys("blocked", "Shift+Enter")
    assert.equal(phases.blocked.open, false)
    await keys("keyboard-open", "Enter")
    assert.equal(phases["keyboard-open"].open, true)
    await keys("keyboard-close", "Escape")
    await command("reconfigure")
    await command("publish-b")
    await click("mouse-open")
    assert.equal(phases["mouse-open"].open, true)
    assert.deepEqual(phases["mouse-open"].selected, ["b"])
    await keys("mouse-close", "Escape")
    await command("disable")
    await click("disabled-click")
    assert.equal(phases["disabled-click"].open, false)
    await command("enable")
    await trigger.focus()
    await command("read-only")
    await keys("readonly-enter", "Enter")
    assert.equal(phases["readonly-enter"].open, false)
    await command("editable")
    await page.keyboard.down("Space")
    await sample("space-down")
    await page.keyboard.up("Space")
    await sample("space-up")
    assert.equal(phases["space-up"].open, true)
    await keys("space-close", "Escape")
    reports.push({ style, native, aligned, phases })
    await page.close()
  }
  const files = [
    "upstream/base/select.tsx",
    "reference/node_modules/@base-ui/react/select/trigger/SelectTrigger.mjs",
    "reference/node_modules/@base-ui/react/internals/use-button/useButton.mjs",
    "reference/select-authored-trigger.html", "reference/select-authored-trigger.tsx", "reference/capture-select-authored-trigger.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-authored-trigger-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(reports.length, "official authored Select Trigger profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
