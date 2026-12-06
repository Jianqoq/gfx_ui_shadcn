import assert from "node:assert/strict"
import {createHash} from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import {chromium} from "playwright-core"
import {createServer} from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const output = path.join(root, "../artifacts")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-text-field-sizing"),
  optimizeDeps: {entries: [path.join(root, "index.html")]},
  server: {port: 4259, strictPort: true},
})
const placeholder = "One\nTwo\nThree\nFour"
const value = `${placeholder}\nFive\nSix`
const inputValue = "Long single-line input ".repeat(7).trimEnd()
const metrics = control => control.evaluate(node => {
  const style = getComputedStyle(node)
  const box = node.getBoundingClientRect()
  return {
    slot: node.dataset.slot,
    height: box.height,
    contentWidth: box.width - Number.parseFloat(style.paddingLeft) - Number.parseFloat(style.paddingRight)
      - Number.parseFloat(style.borderLeftWidth) - Number.parseFloat(style.borderRightWidth),
    leading: parseFloat(style.lineHeight),
    left: node.scrollLeft,
    top: node.scrollTop,
    clientWidth: node.clientWidth,
    clientHeight: node.clientHeight,
    contentHeight: node.scrollHeight,
    selection: [node.selectionStart, node.selectionEnd],
  }
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.SHADCN_CHROME || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const profiles = []
  for (const style of ["nova", "vega"]) {
    for (const width of [640, 920]) {
      const page = await browser.newPage({viewport: {width, height: 640}})
      try {
        await page.goto(`http://127.0.0.1:4259/?scene=inputs&style=${style}`, {waitUntil: "networkidle"})
        await page.evaluate(() => document.fonts.ready)
        await page.getByTestId("light-textarea").evaluate((node, width) => {
          node.closest("section").parentElement.style.width = `${width}px`
        }, width)
        for (const mode of ["light", "dark"]) {
          const textarea = page.getByTestId(`${mode}-textarea`)
          const input = page.getByTestId(`${mode}-input-empty`)
          await textarea.evaluate((node, value) => node.placeholder = value, placeholder)
          const empty = await metrics(textarea)
          await textarea.fill("Short")
          const short = await metrics(textarea)
          await textarea.fill("")
          const cleared = await metrics(textarea)
          assert.equal(empty.slot, "textarea")
          assert.equal(empty.height, 4 * empty.leading + 18)
          assert.equal(short.height, 64)
          assert.equal(cleared.height, empty.height)

          await textarea.evaluate(node => node.style.height = "70px")
          await textarea.fill(value)
          await textarea.press("Control+Home")
          const start = await metrics(textarea)
          await textarea.press("Control+End")
          const end = await metrics(textarea)
          assert.equal(start.height, 70)
          assert.ok(start.top < start.leading)
          assert.deepEqual(start.selection, [0, 0])
          assert.ok(end.top > start.top)
          assert.deepEqual(end.selection, [value.length, value.length])
          await textarea.hover()
          await page.mouse.wheel(0, 200)
          await page.waitForFunction(mode => {
            const node = document.querySelector(`[data-testid=${mode}-textarea]`)
            return node.scrollTop === node.scrollHeight - node.clientHeight
          }, mode)
          const bottom = await metrics(textarea)
          assert.deepEqual(bottom.selection, end.selection)
          await page.mouse.wheel(0, -200)
          await page.waitForFunction(mode => document.querySelector(`[data-testid=${mode}-textarea]`).scrollTop === 0, mode)
          const wheel = await metrics(textarea)
          assert.deepEqual(wheel.selection, end.selection)
          await page.keyboard.type("!")
          const edited = await metrics(textarea)
          assert.equal(await textarea.inputValue(), `${value}!`)
          assert.ok(edited.top > 0)
          await textarea.fill("Short")
          const clamped = await metrics(textarea)
          assert.equal(clamped.top, 0)

          await input.fill(inputValue)
          await input.press("End")
          const inputEnd = await metrics(input)
          await input.press("Home")
          const inputStart = await metrics(input)
          assert.equal(inputEnd.slot, "input")
          assert.ok(inputEnd.left > 0)
          assert.equal(inputStart.left, 0)
          assert.equal(inputStart.top, 0)
          profiles.push({style, mode, width, empty, short, cleared, start, end, bottom, wheel, edited, clamped, inputEnd, inputStart})
        }
      } finally {
        await page.close()
      }
    }
  }
  const files = ["upstream/base/input.tsx", "upstream/base/textarea.tsx", "reference/app.tsx", "reference/capture-text-field-sizing.mjs",
    "reference/generated/reference.css", ...["nova", "vega"].flatMap(style =>
      ["input", "textarea"].map(part => `reference/generated/${style}/${part}.tsx`))]
  const sha256 = Object.fromEntries(await Promise.all(files.map(async file => {
    const bytes = await fs.readFile(path.join(root, "..", file))
    return [file, createHash("sha256").update(bytes).digest("hex")]
  })))
  await fs.writeFile(path.join(output, "browser-text-field-sizing.json"), JSON.stringify({browser: browser.version(), sha256, profiles}, null, 2) + "\n")
  console.log(`${profiles.length} Chromium profiles, Input and Textarea sizing and scrolling`)
} finally {
  await browser?.close()
  await server.close()
}
