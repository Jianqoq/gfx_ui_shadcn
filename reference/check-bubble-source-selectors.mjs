// Read selector precedence from the actual immutable source-generated Bubble parts.
import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { createHash } from "node:crypto"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-bubble-source-selectors"),
  optimizeDeps: { entries: [path.join(root, "bubble-source-selectors.html")] },
  server: { port: 4296, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 850, height: 700 } })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto("http://127.0.0.1:4296/bubble-source-selectors.html?" + new URLSearchParams({ style, mode }))
    await page.locator("[data-probe=raw-wrapped-child]").waitFor()
    await page.evaluate(() => document.fonts.ready)
    const cases = await page.locator("[data-probe]").evaluateAll(hosts => {
      const tokens = getComputedStyle(document.documentElement)
      return hosts.map(host => {
        const shell = host.querySelector("[data-shell]")
        const part = host.querySelector("[data-part]")
        const shellRect = shell.getBoundingClientRect()
        const partCSS = getComputedStyle(part)
        const rgba = value => {
          const canvas = document.createElement("canvas")
          canvas.width = canvas.height = 1
          const ctx = canvas.getContext("2d")
          ctx.fillStyle = value
          ctx.fillRect(0, 0, 1, 1)
          return Array.from(ctx.getImageData(0, 0, 1, 1).data)
        }
        return {
          id: host.dataset.probe,
          variant: shell.getAttribute("data-variant"),
          align: shell.getAttribute("data-align"),
          maxWidth: getComputedStyle(shell).maxWidth,
          width: shellRect.width,
          x: shellRect.x - host.getBoundingClientRect().x,
          slot: part.getAttribute("data-slot"),
          note: part.getAttribute("data-note"),
          tag: part.localName,
          padding: partCSS.padding,
          radius: partCSS.borderTopLeftRadius,
          background: rgba(partCSS.backgroundColor),
          border: rgba(partCSS.borderTopColor),
          themeBackground: rgba(tokens.getPropertyValue("--background")),
        }
      })
    })
    const find = name => cases.find(c => c.id === name)
    assert.equal(find("ghost-data-only").width, 320)
    assert.equal(find("ghost-prop-only").width, 256)
    assert.equal(find("ghost-data-removed").width, 256)
    assert.equal(find("ghost-data-removed").variant, null)
    assert.equal(find("ghost-data-only").radius, find("outline").radius)
    assert.equal(find("ghost-prop-only").radius, find("ghost").radius)
    assert.equal(find("caller-align").x, 180)
    assert.equal(find("caller-content-slot").slot, "caller")
    assert.equal(find("render-content-slot").slot, "rendered")
    assert.equal(find("both-content-slots").slot, "rendered")
    assert.equal(find("both-content-slots").note, "caller-note")
    assert.equal(find("render-slot-removed").slot, null)
    assert.equal(find("render-default-slot").slot, "bubble-content")
    assert.equal(find("render-default-slot").tag, "button")
    assert.deepEqual(find("raw-direct-child").background, find("outline").background)
    assert.equal(find("raw-direct-child").padding, "0px")
    assert.notDeepEqual(find("raw-wrapped-child").background, find("outline").background)
    profiles.push({ style, mode, cases })
    console.log(style, mode, cases.length + " selector cases")
  }

  const sources = {}
  for (const relative of ["upstream/base/bubble.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css"]) {
    const bytes = await fs.readFile(path.resolve(root, "..", relative))
    sources[relative] = createHash("sha256").update(bytes).digest("hex")
  }
  await fs.writeFile(
    path.resolve(root, "../tests/fixtures/bubble-source-selectors-browser.json"),
    JSON.stringify({ sources, profiles }, null, 2) + "\n"
  )
} finally {
  await browser?.close()
  await server.close()
}
