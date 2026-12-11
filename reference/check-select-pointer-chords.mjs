import assert from "node:assert/strict"
import { readFile } from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const repo = path.resolve(import.meta.dirname, "..")
const scenarios = JSON.parse(await readFile(path.join(repo, "tests/fixtures/select-pointer-chords.json"), "utf8"))
const entry = "select-source-parts.html"
const server = await createServer({
  root: import.meta.dirname,
  configLoader: "runner",
  cacheDir: path.join(repo, "artifacts/.vite-select-source-parts"),
  optimizeDeps: { entries: [entry], include: ["@base-ui/react/select"] },
  server: { host: "127.0.0.1", port: 0, watch: null, ws: false },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  for (const style of ["nova", "vega"]) {
    for (const { id, start, actions, states } of scenarios) {
      const page = await browser.newPage({ viewport: { width: 1040, height: 700 } })
      const part = name => page.getByTestId(`light-selected-${name}`)
      const trigger = part("trigger")
      await page.clock.install()
      await page.clock.pauseAt(new Date(Date.now() + 60_000))
      await page.goto(new URL(`${entry}?style=${style}&mode=light&case=selected`, server.resolvedUrls.local[0]).href)
      await trigger.waitFor()
      await page.evaluate(() => document.addEventListener("contextmenu", event => event.preventDefault(), true))
      if (!start.startsWith("trigger")) {
        await trigger.press("ArrowDown")
        await page.clock.runFor(22)
      }
      const move = async name => {
        if (name === "outside") {
          await page.mouse.move(700, 460)
        } else {
          const onTriggerEdge = name === "trigger-edge" || name === "trigger-nudge"
          const rect = await part(onTriggerEdge ? "trigger" : name).boundingBox()
          assert.ok(rect, `${style}/${id}: missing ${name}`)
          const y = onTriggerEdge
            ? rect.y + rect.height - (name === "trigger-edge" ? 3 : 1)
            : rect.y + rect.height / 2
          await page.mouse.move(rect.x + rect.width / 2, y)
        }
      }
      await move(start)
      for (const [index, action] of actions.entries()) {
        if (action === "hold") {
          await page.clock.runFor(480)
        } else if (/[+-]$/.test(action)) {
          await page.mouse[action.endsWith("+") ? "down" : "up"]({ button: action.slice(0, -1) })
        } else {
          await move(action)
        }
        await page.clock.runFor(24)
        const expanded = await trigger.getAttribute("aria-expanded") === "true"
        const value = await part("value").textContent()
        assert.deepEqual(
          [expanded, value],
          [states[index] === "open", states[index] === "blueberry" ? "Blueberry" : "Banana"],
          `${style}/${id} after ${action}`,
        )
      }
      await page.context().close()
    }
    console.log(`${style} Chromium ${browser.version()}: ${scenarios.length} pointer chord sequences`)
  }
} finally {
  await browser?.close()
  await server.close()
}
