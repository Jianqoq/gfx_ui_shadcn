import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const reference = import.meta.dirname
const repo = path.dirname(reference)
const artifacts = path.join(repo, "artifacts")
const cases = JSON.parse(await fs.readFile(path.join(repo, "tests/fixtures/collapsible-touch.json"), "utf8"))
const port = 4398
const server = await createServer({
  root: reference,
  configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-collapsible-touch"),
  optimizeDeps: { entries: ["index.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
await fs.mkdir(artifacts, { recursive: true })
let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const scenes = []
  for (const style of ["nova", "vega"]) {
    const page = await browser.newPage({ viewport: { width: 920, height: 900 }, hasTouch: true })
    try {
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      await page.goto(`http://127.0.0.1:${port}/?scene=collapsibles&style=${style}`, { waitUntil: "networkidle" })
      await page.getByTestId("light-veto-trigger").waitFor()
      page.on("framenavigated", frame => {
        if (frame === page.mainFrame()) errors.push("Fixture reloaded during touch capture")
      })
      const states = []
      for (const mode of ["light", "dark"]) for (const { id, actions } of cases) {
        const key = `${mode}-${id}`
        for (const action of ["initial", ...actions]) {
          if (action !== "initial") {
            const box = await page.getByTestId(`${key}-${action}`).boundingBox()
            assert(box, `${key}-${action}`)
            await page.touchscreen.tap(box.x + box.width / 2, box.y + box.height / 2)
            await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))))
          }
          states.push(await page.evaluate(({ key, action }) => {
            const part = suffix => document.querySelector(`[data-testid="${key}-${suffix}"]`)
            const trigger = part("trigger")
            const expanded = trigger.getAttribute("aria-expanded") === "true"
            return {
              key, action, expanded,
              enabled: trigger.getAttribute("aria-disabled") !== "true",
              name: trigger.textContent,
              counter: expanded ? part("counter").textContent : null,
              events: (window.collapsibleEvents ?? []).filter(event => event.id === key),
            }
          }, { key, action }))
        }
      }
      assert.deepEqual(errors, [])
      scenes.push({ style, states })
    } finally {
      await page.close()
    }
  }
  await fs.writeFile(path.join(artifacts, "browser-collapsible-touch.json"),
    JSON.stringify({ browser: browser.version(), scenes }, null, 2) + "\n")
  console.log(`${scenes.length} Collapsible touch scenes and ${scenes.flatMap(scene => scene.states).length} states`)
} finally {
  await browser?.close()
  await server.close()
}
