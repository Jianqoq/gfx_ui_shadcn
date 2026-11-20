import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.resolve(root, "../artifacts")
const capture = process.argv.includes("--capture")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-button-group-slots"),
  optimizeDeps: { entries: [path.join(root, "button-group-slots.html")] },
  server: { port: 4349, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: {width: 420, height: 260} })
  if (capture) await fs.mkdir(artifacts, { recursive: true })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const orientation of ["horizontal", "vertical"]) {
    const profile = [style, mode, orientation].join("-")
    await page.goto("http://127.0.0.1:4349/button-group-slots.html?" + new URLSearchParams({style, mode, orientation}))
    const group = page.locator("[data-group]")
    await group.waitFor()
    await page.evaluate(() => document.fonts.ready)
    const before = page.getByRole("button", {name: "Before"})
    const after = page.getByRole("button", {name: "After"})
    const next = page.getByRole("button", {name: "Next slot"})
    await page.keyboard.press("Tab")
    const originals = await group.locator(":scope > [data-case]").elementHandles()
    const phases = []
    for (const index of [0, 1, 2, 3, 4, 0]) {
      await page.locator(`[data-phase="${index}"]`).waitFor()
      const state = await group.evaluate(async (root, originals) => {
        const parts = [...root.querySelectorAll(":scope > [data-case]")]
        if (!parts.every((part, i) => part === originals[i])) throw new Error("React replaced a slot root")
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
        await Promise.allSettled(parts.flatMap(part => part.getAnimations().map(animation => animation.finished)))
        const origin = root.getBoundingClientRect()
        return {
          gap: parseFloat(getComputedStyle(root).gap) || 0,
          parts: parts.map(part => {
            const rect = part.getBoundingClientRect()
            const css = getComputedStyle(part)
            return {
              id: part.dataset.case, slot: part.getAttribute("data-slot"),
              bounds: [rect.x - origin.x, rect.y - origin.y, rect.width, rect.height],
              radii: [css.borderTopLeftRadius, css.borderTopRightRadius, css.borderBottomRightRadius, css.borderBottomLeftRadius].map(parseFloat),
              borders: [css.borderTopWidth, css.borderRightWidth, css.borderBottomWidth, css.borderLeftWidth].map(parseFloat),
            }
          }),
        }
      }, originals)
      assert.equal(state.gap, index === 3 ? 8 : 0)
      const leading = orientation === "horizontal" ? 3 : 0
      assert.equal(state.parts[2].borders[leading], index === 1 || index === 4 ? 1 : 0)
      assert.equal(await before.evaluate(button => button === document.activeElement), true)
      phases.push({index, ...state})
      if (capture && (index === 1 || index === 3)) {
        await page.screenshot({ path: path.join(artifacts, `browser-button-group-slots-${profile}-${index}.png`) })
      }
      await next.evaluate(button => button.click())
    }
    await page.keyboard.press("Tab")
    assert.equal(await after.evaluate(button => button === document.activeElement), true)
    profiles.push({style, mode, orientation, phases})
  }
  const sources = {}
  for (const name of [
    "upstream/base/button-group.tsx", "upstream/base/button.tsx", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "assets/Inter.ttf", "reference/package-lock.json", "reference/button-group-slots.tsx",
  ]) sources[name] = createHash("sha256").update(await fs.readFile(path.join(root, "..", name))).digest("hex")
  const lines = ["{", '  "sources": ' + JSON.stringify(sources) + ",", '  "profiles": [']
  for (const [index, {style, mode, orientation, phases}] of profiles.entries()) {
    lines.push('    {"style":' + JSON.stringify(style) + ',"mode":' + JSON.stringify(mode) + ',"orientation":' + JSON.stringify(orientation) + ',"phases":[')
    lines.push(phases.map(phase => "      " + JSON.stringify(phase)).join(",\n"))
    lines.push("    ]}" + (index < profiles.length - 1 ? "," : ""))
  }
  lines.push("  ]", "}", "")
  await fs.writeFile(path.join(root, "../tests/fixtures/button-group-slots-browser.json"), lines.join("\n"))
  console.log("ButtonGroup live slots:", profiles.length, "profiles across six snapshots")
} finally {
  await browser?.close()
  await server.close()
}
