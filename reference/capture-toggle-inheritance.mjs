import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const artifacts = path.join(repo, "artifacts")
await fs.mkdir(artifacts, { recursive: true })
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["toggle-inheritance.html"] },
  server: { host: "127.0.0.1", port: 4290, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 420, height: 240 }, deviceScaleFactor: 1 })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    await page.goto("http://127.0.0.1:4290/toggle-inheritance.html?" + new URLSearchParams({ style, mode }))
    const id = key => page.getByTestId(key)
    const icon = key => id(key).locator('[data-part="icon"]')
    await id("plain").waitFor()
    await page.addStyleTag({ content: "*, *::before, *::after { transition-duration: 0s !important; animation-duration: 0s !important; }" })
    await page.evaluate(() => {
      window.originalContent = [...document.querySelectorAll('[data-part]')]
      return document.fonts.ready
    })
    const capture = async key => page.screenshot({
      path: path.join(artifacts, ["browser-toggle-inheritance", style, mode, key].join("-") + ".png"),
      animations: "disabled",
    })
    const clickIcon = async key => {
      const b = await icon(key).boundingBox()
      await page.mouse.click(b.x + b.width / 2, b.y + b.height / 2)
    }
    const phases = []
    const read = async (action, log, pressed, screenshot = false) => {
      if (screenshot) await capture(action)
      assert.deepEqual(JSON.parse(await id("events").getAttribute("data-values")), log, action)
      const boxes = await page.evaluate(() => {
        const current = document.querySelectorAll('[data-part]')
        if (!window.originalContent.every((node, index) => node === current[index])) throw new Error("Authored nodes changed")
        const pixel = css => {
          const context = document.createElement("canvas").getContext("2d")
          context.fillStyle = css
          context.fillRect(0, 0, 1, 1)
          return Array.from(context.getImageData(0, 0, 1, 1).data)
        }
        const box = (node, x0, y0) => {
          const {x, y, width, height} = node.getBoundingClientRect()
          return [x - x0, y - y0, width, height]
        }
        return ["plain", "explicit"].map(id => {
          const root = document.querySelector('[data-testid="' + id + '"]')
          const label = root.querySelector('[data-part="label"]')
          const icon = root.querySelector('[data-part="icon"]')
          const {x, y} = root.getBoundingClientRect()
          const rs = getComputedStyle(root), ls = getComputedStyle(label), is = getComputedStyle(icon)
          return {
            id, box: box(root, 0, 0), label: box(label, x, y), icon: box(icon, x, y),
            padding: [rs.paddingLeft, rs.paddingRight].map(parseFloat),
            font: [ls.fontSize, ls.lineHeight, ls.fontWeight].map(parseFloat),
            color: pixel(ls.color), iconColor: pixel(is.color),
            shrink: is.flexShrink, pointerEvents: is.pointerEvents,
            pressed: root.getAttribute("aria-pressed") === "true",
          }
        })
      })
      assert.deepEqual(boxes.map(row => row.pressed), [pressed, false], action)
      phases.push({ action, events: log, boxes })
      return boxes
    }
    const initial = await read("initial", [], false, true)
    assert.deepEqual(initial[0].icon.slice(2), style === "nova" ? [14, 14] : [16, 16])
    assert.deepEqual(initial[0].font.slice(0, 2), style === "nova" ? [12.8, 20] : [14, 20])
    assert.equal(initial[0].font[2], 500)
    assert.deepEqual(initial[0].padding, [6, 10])
    assert.equal(initial[0].pointerEvents, "none")
    assert.equal(initial[0].shrink, "0")
    assert.deepEqual(initial[1].icon.slice(2), [24, 24])
    assert.deepEqual(initial[1].font, [18, 22, 700])
    assert.deepEqual(initial[1].padding, [8, 6])
    assert.equal(initial[1].pointerEvents, "auto")

    await id("plain").hover()
    const hovered = await read("hover", [], false, true)
    assert.notDeepEqual(initial[0].color, hovered[0].color)
    assert.deepEqual(hovered[0].color, hovered[0].iconColor)
    await clickIcon("plain")
    const pressed = ["content", "toggle:true"]
    await page.mouse.move(390, 200)
    const clicked = await read("click-plain", pressed, true, true)
    assert.deepEqual(initial[0].color, clicked[0].color)
    await id("marker").click()
    const moved = await read("marker-end", pressed, true)
    assert.deepEqual(moved[0].padding, [10, 6])
    await id("size").click()
    const larger = await read("size", pressed, true)
    assert.deepEqual(larger[0].icon.slice(2), [16, 16])
    assert.deepEqual(larger[0].font, [14, 20, 500])
    assert.deepEqual(larger[0].padding, [10, 8])
    assert.deepEqual(larger[1].icon.slice(2), [24, 24])
    await clickIcon("explicit")
    await read("click-explicit", [...pressed, "explicit-svg"], true)
    await id("marker").click()
    const unmarked = await read("marker-clear", [...pressed, "explicit-svg"], true)
    assert.deepEqual(unmarked[0].padding, [10, 10])
    assert.deepEqual(errors, [])
    reports.push({ style, mode, phases })
    await page.close()
  }
  const paths = [
    "upstream/base/toggle.tsx", "upstream/base/toggle-group.tsx", "upstream/base/button.tsx",
    "upstream/styles/nova.css", "upstream/styles/vega.css", "reference/package-lock.json",
    "reference/generate.mjs", "reference/toggle-inheritance.html", "reference/toggle-inheritance.tsx",
    "reference/capture-toggle-inheritance.mjs",
    "reference/node_modules/@base-ui/react/toggle/Toggle.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(paths.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/toggle-inheritance-browser.json"), JSON.stringify({
    browser: await browser.version(), sources, reports,
  }, null, 2) + "\n")
  console.log(reports.length + " Toggle inheritance scenes / " +
    reports.reduce((n, report) => n + report.phases.length, 0) + " states")
} finally {
  await browser?.close()
  await server.close()
}
