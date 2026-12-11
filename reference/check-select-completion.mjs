import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "select-source-parts.html"
const server = await createServer({
  root,
  configLoader: "runner",
  cacheDir: path.join(root, "../artifacts/.vite-select-completion"),
  optimizeDeps: { entries: [entry] },
  server: { host: "127.0.0.1", port: 0, strictPort: false, watch: null, ws: false },
})

const cases = [
  { name: "initially-open", initialOpen: true, steps: [[null, true], [false, true]] },
  { name: "reverse-close", steps: [[true, true], [null, true, 12], [false, false], [true, true], [true, true], [false, true]] },
  { name: "reverse-open", steps: [[true, false], [false, true], [true, true]] },
]

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const records = []
  for (const style of ["nova", "vega"]) {
    for (const spec of cases) {
      const page = await browser.newPage({ viewport: { width: 760, height: 640 } })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      const query = new URLSearchParams({
        "popup-phases": "", style, "initial-open": String(Boolean(spec.initialOpen)),
      })
      await page.goto(new URL(`${entry}?${query}`, server.resolvedUrls.local[0]).href)
      await page.getByRole("combobox").waitFor()
      await page.addStyleTag({ content: `
        [data-slot=select-content] {
          animation-duration: 3000ms !important;
          transition-duration: 3000ms !important;
        }
      ` })
      const checkpoints = []
      for (const [open, settle, offset] of spec.steps) {
        const checkpoint = await page.evaluate(async ({ open, settle, offset }) => {
          const frames = async () => {
            for (let frame = 0; frame < 4; frame++) await new Promise(requestAnimationFrame)
          }
          const popup = () => document.querySelector("[data-slot=select-content]")
          if (open !== null) {
            document.dispatchEvent(new CustomEvent("select-fixture-open", { detail: open }))
          }
          if (offset !== undefined) {
            document.dispatchEvent(new CustomEvent("select-fixture-offset", { detail: offset }))
          }
          await frames()
          const animations = popup()?.getAnimations() ?? []
          if (settle) {
            for (const animation of animations) animation.finish()
            await frames()
          }
          return {
            open,
            offset,
            settle,
            animating: animations.some(animation => animation.playState !== "finished" && !settle),
            popup: popup() !== null,
            completions: JSON.parse(document.querySelector('[data-testid="select-completions"]').value || "[]"),
          }
        }, { open, settle, offset })
        assert.ok(settle || checkpoint.animating, `${style}/${spec.name}: expected an in-flight transition`)
        checkpoints.push(checkpoint)
      }
      assert.deepEqual(errors, [])
      records.push({ style, name: spec.name, initialOpen: Boolean(spec.initialOpen), checkpoints })
      console.log(`${style}/${spec.name}: ${checkpoints.map(step => JSON.stringify(step.completions)).join(" ")}`)
      await page.close()
    }
  }
  await fs.writeFile(
    path.join(root, "../tests/fixtures/select-completion-browser.json"),
    JSON.stringify(records, null, 2) + "\n",
  )
} finally {
  await browser?.close()
  await server.close()
}
