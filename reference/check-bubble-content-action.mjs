// Capture the actual polymorphic source root, hover endpoints and keyboard focus.
import assert from "node:assert/strict"
import fs from "node:fs/promises"
import { createHash } from "node:crypto"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.resolve(root, "../artifacts")
const capture = process.argv.includes("--capture")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-bubble-content-action"),
  optimizeDeps: { entries: [path.join(root, "bubble-content-action.html")] },
  server: { port: 4289, strictPort: true },
})
const variants = ["default", "secondary", "muted", "tinted", "outline", "ghost", "destructive"]

async function styleOf(locator) {
  return locator.evaluate(element => {
    for (const animation of element.getAnimations()) {
      if (animation instanceof CSSTransition) animation.finish()
    }
    const style = getComputedStyle(element)
    const context = document.createElement("canvas").getContext("2d")
    const rgba = color => {
      context.clearRect(0, 0, 1, 1)
      context.fillStyle = color
      context.fillRect(0, 0, 1, 1)
      return Array.from(context.getImageData(0, 0, 1, 1).data)
    }
    const { x, y, width, height } = element.getBoundingClientRect()
    return {
      box: { x, y, width, height },
      tag: element.localName,
      slot: element.dataset.slot,
      focused: element.matches(":focus-visible"),
      background: rgba(style.backgroundColor),
      foreground: rgba(style.color),
      border: rgba(style.borderTopColor),
      radius: style.borderTopLeftRadius,
      padding: style.padding,
      outline: style.outlineStyle,
      shadow: style.boxShadow,
      align: style.textAlign,
      transition: [style.transitionProperty, style.transitionDuration, style.transitionTimingFunction],
    }
  })
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 840, height: 700 } })
  await fs.mkdir(artifacts, { recursive: true })
  const profiles = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const search = new URLSearchParams({ style, mode })
      await page.goto("http://127.0.0.1:4289/bubble-content-action.html?" + search)
      await page.mouse.move(834, 690)
      const parts = []
      const screenshot = state => capture
        ? page.screenshot({ path: path.join(artifacts, "browser-bubble-action-" + style + "-" + mode + "-" + state + ".png") })
        : undefined
      await page.locator("[data-testid=placeholder-link]").waitFor()
      await page.evaluate(() => document.fonts.ready)
      await screenshot("idle")
      for (const variant of variants) {
        for (const [part, tag] of [["passive", "div"], ["button", "button"], ["link", "a"]]) {
          const id = variant + "-" + part
          const item = page.getByTestId(id)
          const idle = await styleOf(item)
          assert.equal(idle.tag, tag, id)
          assert.equal(idle.slot, "bubble-content", id)
          await item.hover()
          const hover = await styleOf(item)
          await screenshot(id + "-hover")
          await page.mouse.move(834, 690)
          await styleOf(item)
          if (part === "passive") {
            assert.deepEqual(hover.background, idle.background, id)
          } else {
            assert.notDeepEqual(hover.background, idle.background, id)
          }
          parts.push({ id, idle, hover })
        }
      }
      for (const part of parts.filter(part => part.id.endsWith("-button") || part.id.endsWith("-link"))) {
        await page.keyboard.press("Tab")
        const active = await page.evaluate(() => document.activeElement.dataset.testid)
        assert.equal(active, part.id)
        const locator = page.getByTestId(part.id)
        const focus = await styleOf(locator)
        assert.equal(focus.focused, true, part.id)
        assert.notDeepEqual(focus.border, part.idle.border, part.id)
        assert.notEqual(focus.shadow, "none", part.id)
        part.focus = focus
        await screenshot(part.id + "-focus")
        if (part.id.startsWith("default-")) {
          await page.keyboard.press("Enter")
          assert.equal(await locator.getAttribute("data-activations"), "1")
          await page.keyboard.press("Space")
          assert.equal(await locator.getAttribute("data-activations"), part.id.endsWith("-button") ? "2" : "1")
        }
      }
      await page.keyboard.press("Tab")
      assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), undefined)
      const exceptions = []
      for (const id of ["disabled-button", "placeholder-link"]) {
        const item = page.getByTestId(id)
        const idle = await styleOf(item)
        await item.hover()
        const hover = await styleOf(item)
          await screenshot(id + "-hover")
        assert.notDeepEqual(hover.background, idle.background, id)
        exceptions.push({ id, idle, hover })
      }
      profiles.push({ style, mode, parts, exceptions })
      console.log(style, mode, parts.length + " renders, 14 keyboard focuses, 2 non-tabbable hover cases")
    }
  }
  const output = path.resolve(root, "../artifacts/bubble-content-action-browser.json")
  await fs.mkdir(path.dirname(output), { recursive: true })
  await fs.writeFile(output, JSON.stringify(profiles, null, 2) + "\n")
  if (process.argv.includes("--write-fixture")) {
    const relativeFiles = ["upstream/base/bubble.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css"]
    const project = path.dirname(root)
    const sources = {}
    for (const relative of relativeFiles) {
      const bytes = await fs.readFile(path.join(project, relative))
      sources[relative] = createHash("sha256").update(bytes).digest("hex")
    }
    const paint = ({ background, foreground, border }) => [background, foreground, border]
    const fixtures = profiles.map(({ style, mode, parts, exceptions }) => ({
      style, mode,
      transition: parts.find(part => part.id === "default-button").idle.transition,
      variants: variants.map(variant => {
        const button = parts.find(part => part.id === variant + "-button")
        const link = parts.find(part => part.id === variant + "-link")
        assert.deepEqual(paint(button.idle), paint(link.idle), variant)
        assert.deepEqual(paint(button.hover), paint(link.hover), variant)
        assert.deepEqual(paint(button.focus), paint(link.focus), variant)
        const { x, y, width, height } = element.getBoundingClientRect()
    return {
      box: { x, y, width, height },
          variant,
          idle: paint(button.idle),
          hover: paint(button.hover),
          focus: paint(button.focus),
          focusShadow: button.focus.shadow,
        }
      }),
      exceptions: exceptions.map(({ id, idle, hover }) => ({ id, idle: paint(idle), hover: paint(hover) })),
    }))
    const fixture = path.join(project, "tests/fixtures/bubble-content-action-browser.json")
    await fs.writeFile(fixture, JSON.stringify({ sources, profiles: fixtures }, null, 2) + "\n")
  }
} finally {
  await browser?.close()
  await server.close()
}
