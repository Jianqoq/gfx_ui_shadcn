import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "attachment.html"
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-keyboard"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4239, strictPort: true },
})
await server.listen()

let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 900, height: 900 }, reducedMotion: "reduce" })
  for (const style of ["nova", "vega"]) {
    await page.goto("http://127.0.0.1:4239/" + entry + "?style=" + style)
    await page.getByTestId("group").waitFor()
    await page.evaluate(() => {
      const source = document.querySelector('[data-testid="group"]')
      const host = source.parentElement
      const group = source.cloneNode(false)
      const attachment = source.firstElementChild.cloneNode(false)
      const trigger = document.querySelector('[data-testid="h-default-trigger"]').cloneNode(false)
      const configure = ({ size = 340, widths = [264, 264, 264], dir = "ltr", controls = [] }) => {
        const before = document.createElement("button")
        before.id = "before"
        const after = document.createElement("button")
        after.id = "after"
        const viewport = group.cloneNode(false)
        viewport.id = "viewport"
        viewport.dir = dir
        viewport.style.width = size + "px"
        widths.forEach((width, i) => {
          const card = attachment.cloneNode(false)
          Object.assign(card.style, {
            width: width + "px", maxWidth: "none", padding: "0", minWidth: "0px", height: "40px",
          })
          const type = controls[i]
          if (type) {
            const control = type === "edit" ? document.createElement("input") : trigger.cloneNode(false)
            control.id = "control-" + i
            if (type === "disabled") control.disabled = true
            if (type === "programmatic") control.tabIndex = -1
            if (type === "claimed") {
              control.addEventListener("keydown", event => {
                if (event.key === "ArrowRight") {
                  event.preventDefault()
                  control.dataset.claimed = String(Number(control.dataset.claimed ?? 0) + 1)
                }
              })
            }
            if (type === "edit") {
              control.value = "Filename"
              control.style.width = "120px"
            }
            card.append(control)
          }
          viewport.append(card)
        })
        host.replaceChildren(before, viewport, after)
        before.focus()
      }
      window.prepareAttachmentKeyboard = configure
    })
    const prepare = options => page.evaluate(options => window.prepareAttachmentKeyboard(options), options)
    const snapshot = () => page.evaluate(() => {
      const group = document.querySelector("#viewport")
      const target = document.activeElement
      const bounds = group.getBoundingClientRect()
      const focus = target.getBoundingClientRect()
      return {
        focus: target.id,
        offset: group.scrollLeft,
        contained: focus.left >= bounds.left && focus.right <= bounds.right,
        selection: target instanceof HTMLInputElement ? target.selectionStart : null,
        claimed: Number(target.dataset.claimed ?? 0),
      }
    })
    const press = async key => {
      await page.keyboard.press(key)
      await page.waitForTimeout(310)
      return snapshot()
    }
    const keys = async sequence => {
      const result = []
      for (const key of sequence) result.push(await press(key))
      return result
    }
    await prepare({})
    const keyboard = await keys(["Tab", "Home", "ArrowRight", "ArrowRight", "End", "ArrowLeft", "PageUp", "ArrowLeft"])
    await prepare({ size: 900 })
    const noOverflow = await press("Tab")
    await prepare({ controls: ["disabled", "programmatic", null] })
    const unavailable = await press("Tab")
    await prepare({ controls: [null, "trigger", "trigger"] })
    const reveals = await keys(["Tab", "Tab", "Shift+Tab", "ArrowRight", "ArrowLeft"])
    await prepare({ controls: ["edit", null, null] })
    const editing = await keys(["Tab", "Home", "ArrowRight", "ArrowRight"])
    await page.keyboard.press("ArrowLeft")
    await page.keyboard.insertText("X")
    assert.equal(await page.locator("#control-0").inputValue(), "FXilename")
    await prepare({ controls: ["claimed", null, null] })
    const claimed = await keys(["Tab", "ArrowRight"])
    await prepare({ dir: "rtl" })
    const rtl = await keys(["Tab", "ArrowLeft", "ArrowLeft", "ArrowRight"])
    await prepare({ size: 220, widths: [120, 360, 150] })
    const oversized = await keys(["Tab", "ArrowRight", "ArrowRight", "ArrowRight", "ArrowRight", "ArrowRight", "ArrowRight", "ArrowLeft"])
    const offsets = values => values.map(value => value.offset)
    const focusOrder = values => values.map(value => value.focus)
    assert.deepEqual(focusOrder(keyboard), Array(keyboard.length).fill("viewport"))
    assert.deepEqual(offsets(keyboard), [0, 0, 272, 476, 476, 272, 272, 0])
    assert.equal(noOverflow.focus, "after")
    assert.equal(unavailable.focus, "viewport")
    assert.deepEqual(focusOrder(reveals), [
      "control-1", "control-2", "control-1", "control-1", "control-1",
    ])
    assert.deepEqual(offsets(reveals), [0, 476, 476, 476, 272])
    assert.deepEqual(reveals.map(value => value.contained), [false, true, false, false, true])
    assert.deepEqual(editing.map(value => value.selection), [0, 0, 1, 2])
    assert.deepEqual(offsets(editing), [0, 0, 0, 0])
    assert.deepEqual(focusOrder(claimed), ["control-0", "control-0"])
    assert.deepEqual(offsets(claimed), [0, 0])
    assert.deepEqual(claimed.map(value => value.claimed), [0, 1])
    assert.deepEqual(offsets(rtl), [0, -272, -476, -272])
    assert.deepEqual(offsets(oversized), [0, 128, 168, 208, 248, 276, 434, 276])
    console.log(style, "Tab fallback, focus reveal, editor input, claimed arrows and directional snapping matched")
  }
} finally {
  await browser?.close()
  await server.close()
}
