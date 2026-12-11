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
  optimizeDeps: { entries: ["select-item-root.html"] },
  server: { host: "127.0.0.1", port: 4334, strictPort: true, watch: null, ws: false },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"])
    for (const native of [false, true]) for (const aligned of [false, true]) {
      const page = await browser.newPage({ viewport: { width: 480, height: 410 } })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      const url = new URL("http://127.0.0.1:4334/select-item-root.html")
      url.searchParams.set("style", style)
      if (mode === "dark") url.searchParams.set("dark", "")
      if (native) url.searchParams.set("native", "")
      if (aligned) url.searchParams.set("aligned", "")
      await page.goto(url.toString())
      await page.addStyleTag({ content: "* { transition-duration: 0s !important; animation-duration: 0s !important; }" })
      await page.evaluate(() => document.fonts.ready)
      const trigger = page.getByTestId("trigger")
      const option = page.getByTestId("option")
      const toggle = name => page.getByTestId(name).evaluate(button => button.click())
      const reopen = async () => {
        await trigger.focus()
        await page.keyboard.press("ArrowDown")
        await option.waitFor()
        await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
      }
      const state = async () => ({
        open: (await trigger.getAttribute("aria-expanded")) === "true",
        value: await page.getByTestId("value").textContent(),
        counts: (await page.getByTestId("counts").textContent()).split(",").map(Number),
      })
      const root = () => option.evaluate(node => ({
        tag: node.tagName,
        slot: node.dataset.slot,
        authored: node.dataset.authored,
        role: node.getAttribute("role"),
        focused: document.activeElement === node,
        selected: node.getAttribute("aria-selected") === "true",
        disabled: node.getAttribute("aria-disabled") === "true",
        padding: node.querySelector("[data-testid=label]").getBoundingClientRect().left - node.getBoundingClientRect().left,
      }))
      await reopen()
      const initial = await root()
      assert.deepEqual(initial, {
        tag: native ? "BUTTON" : "SECTION", slot: "select-item",
        authored: native ? "button" : "section", role: "option",
        focused: false, selected: false, disabled: false, padding: 12,
      })
      const initialRoot = await option.elementHandle()
      await page.keyboard.press("End")
      const focus = await root()
      assert.deepEqual(focus, { ...initial, focused: true, padding: native ? 12 : 18 })
      assert.equal(await option.evaluate((node, initialRoot) => node === initialRoot, initialRoot), true)
      await page.keyboard.press("Space")
      const keyVeto = await state()
      assert.deepEqual(keyVeto, { open: true, value: "Banana", counts: [1, 0] })
      await toggle("key-veto")
      await page.keyboard.press("Space")
      const keyClickVeto = await state()
      assert.deepEqual(keyClickVeto, { open: true, value: "Banana", counts: [1, 1] })
      await page.getByTestId("label").click()
      const pointerVeto = await state()
      assert.deepEqual(pointerVeto, { open: true, value: "Banana", counts: [1, 2] })
      await toggle("click-veto")
      await page.getByTestId("label").click()
      const picked = await state()
      assert.deepEqual(picked, { open: false, value: "Green Apple", counts: [1, 3] })
      await reopen()
      const selected = await root()
      assert.deepEqual(selected, { ...focus, selected: true })
      await toggle("disable")
      await page.keyboard.press("End")
      const disabled = await root()
      assert.deepEqual(disabled, { ...selected, disabled: true })
      await page.keyboard.press("Space")
      assert.deepEqual(await state(), { ...picked, open: true })
      assert.deepEqual(errors, [])
      reports.push({ style, mode, native, aligned, initial, focus, keyVeto, keyClickVeto, pointerVeto, picked, selected, disabled })
      await page.close()
    }
  const files = [
    "upstream/base/select.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/node_modules/@base-ui/react/select/item/SelectItem.mjs",
    "reference/node_modules/@base-ui/react/internals/useRenderElement.mjs",
    "reference/node_modules/@base-ui/react/internals/use-button/useButton.mjs",
    "reference/select-item-root.html", "reference/select-item-root.tsx", "reference/capture-select-item-root.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-item-root-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(reports.length, "official authored Select root profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
