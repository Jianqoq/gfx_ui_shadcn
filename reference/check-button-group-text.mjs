// Run the installed source through the same inherited and owner-authored updates.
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
const phases = [
  ["initial"], ["late"], ["authored", 17, 24], ["fractional", 17.375, 24],
  ["off-grid", 22.37, 32], ["capped", 34, 42], ["below-minimum", 13.75, 20],
]
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-button-group-text"),
  optimizeDeps: {
    entries: [path.join(root, "button-group-text.html")],
    include: ["@base-ui/react/input"],
  },
  server: { port: 4342, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 600, height: 160 } })
  if (capture) await fs.mkdir(artifacts, { recursive: true })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto("http://127.0.0.1:4342/button-group-text.html?" + new URLSearchParams({ style, mode }))
    await page.waitForFunction(() => typeof window.setGroupTextPhase === "function")
    await page.evaluate(() => document.fonts.ready)
    const states = []
    for (const [phase, fontSize, lineHeight] of phases) {
      await page.evaluate(phase => window.setGroupTextPhase(phase), phase)
      await page.locator(`main[data-phase=${phase}]`).waitFor()
      // The joined Outline button transitions the inherited color along with its other ink.
      await page.getByTestId("after").evaluate(async el => {
        el.getBoundingClientRect()
        await Promise.all(el.getAnimations().map(animation => animation.finished))
      })
      const actual = await page.evaluate(() => Object.fromEntries(
        [...document.querySelectorAll("[data-testid]:not(output)")].map(el => {
          const css = getComputedStyle(el)
          const box = el.getBoundingClientRect()
          return [el.dataset.testid, {
            tag: el.localName, slot: el.dataset.slot ?? null, color: css.color,
            fontSize: parseFloat(css.fontSize), lineHeight: parseFloat(css.lineHeight),
            fontWeight: Number(css.fontWeight), family: css.fontFamily, pointerEvents: css.pointerEvents,
            box: [box.x, box.y, box.width, box.height],
            leftBorder: parseFloat(css.borderLeftWidth),
          }]
        })
      ))
      const ink = phase === "initial" ? "rgb(174, 25, 57)" : "rgb(23, 75, 171)"
      assert.equal(actual.after.color, ink)
      assert.equal(actual.after.fontWeight, 500)
      for (const id of ["prefix-label", "late-label"]) if (actual[id]) {
        const row = actual[id]
        assert.deepEqual([row.fontSize, row.lineHeight, row.fontWeight, row.family, row.color],
          [14, 20, 500, "Inter", ink])
      }
      assert.equal(actual.rendered.tag, "button")
      assert.equal(actual.rendered.slot, "button-group-text")
      assert.equal(actual.rendered.leftBorder, 0)
      assert.equal(actual["account-label"].tag, "label")
      assert.equal(actual["account-label"].slot, "button-group-text")
      assert.equal(actual["account-caption"].lineHeight, 20)
      assert.equal(actual["account-input"].leftBorder, 0)
      for (const [id, dimensions] of [["default-icon", [16, 16]], ["authored-icon", [20, 18]]]) {
        if (actual[id]) {
          assert.equal(actual[id].color, ink)
          assert.equal(actual[id].pointerEvents, "none")
          assert.deepEqual(actual[id].box.slice(-2), dimensions)
        }
      }
      const caption = actual["render-label"]
      assert.deepEqual([caption.fontSize, caption.lineHeight, caption.fontWeight, caption.color],
        fontSize === undefined ? [14, 20, 500, ink] : [fontSize, lineHeight, 600, "rgb(71, 105, 31)"])
      assert.equal(await page.getByTestId("render-label").evaluate(el => getComputedStyle(el).fontOpticalSizing), "auto")
      const opticalControl = phase === "authored" ? await page.getByTestId("render-label").evaluate(
        el => {
          const previous = el.style.fontOpticalSizing
          el.style.fontOpticalSizing = "none"
          const width = el.getBoundingClientRect().width
          el.style.fontOpticalSizing = previous
          return width
        }
      ) : null
      states.push({ phase, actual, opticalControl })
      if (capture && phase !== "initial") {
        await page.screenshot({ path: path.join(artifacts, `browser-button-group-text-${style}-${mode}-${phase}.png`) })
      }
    }
    await page.keyboard.press("Tab")
    assert.ok(await page.getByTestId("rendered").evaluate(el => el === document.activeElement))
    await page.keyboard.press("Enter")
    assert.equal(await page.getByTestId("presses").textContent(), "1")
    await page.getByTestId("account-caption").click()
    const account = page.getByRole("textbox", { name: "Account" })
    assert.ok(await account.evaluate(el => el === document.activeElement))
    await page.keyboard.type("archive")
    assert.equal(await account.inputValue(), "archive")
    profiles.push({ style, mode, states })
  }
  const sources = {}
  for (const file of ["upstream/base/button-group.tsx", "upstream/base/input.tsx",
    "upstream/base/label.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css"]) {
    sources[file] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", file))).digest("hex")
  }
  await fs.writeFile(path.resolve(root, "../tests/fixtures/button-group-text-browser.json"), JSON.stringify({ sources, profiles }, null, 2) + "\n")
  console.log(`ButtonGroupText: ${profiles.length} Chromium profiles, ${profiles.length * phases.length} retained content states`)
} finally {
  await browser?.close()
  await server.close()
}
