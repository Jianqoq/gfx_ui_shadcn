import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const reference = import.meta.dirname
const root = path.dirname(reference)
const out = path.join(root, "artifacts")
const fixture = JSON.parse(await fs.readFile(path.join(root, "tests/fixtures/checkbox-touch.json"), "utf8"))
const port = 4397
const server = await createServer({
  root: reference,
  configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(out, ".vite-checkbox-touch"),
  optimizeDeps: { entries: ["checkbox-surface.html", "checkbox-group.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})

let browser
try {
  await fs.mkdir(out, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const scenes = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const [kind, { viewport: [width, height], ids, steps }] of Object.entries(fixture)) {
      const page = await browser.newPage({ viewport: { width, height }, hasTouch: true })
      try {
        const query = new URLSearchParams({ style, mode })
        await page.goto("http://127.0.0.1:" + port + "/checkbox-" + kind + ".html?" + query)
        await page.getByRole("checkbox", { name: ids[0], exact: true }).waitFor()
        const states = []
        for (const { phase, point, activate } of steps) {
          if (point) await page.touchscreen.tap(...point)
          if (activate) await page.getByTestId(activate).evaluate(node => node.click())
          await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
          const state = await page.evaluate(ids => {
            const part = id => document.querySelector('[data-testid="' + id + '"]')
            const changes = part("changes")
            return {
              checked: ids.map(id => part(id).getAttribute("aria-checked")),
              enabled: ids.map(id => part(id).getAttribute("aria-disabled") !== "true"),
              changes: changes ? JSON.parse(changes.textContent) : null,
            }
          }, ids)
          states.push({ phase, ...state })
        }
        scenes.push({ style, mode, kind, states })
      } finally {
        await page.close()
      }
    }
  }
  await fs.writeFile(path.join(out, "browser-checkbox-touch.json"),
    JSON.stringify({ browser: browser.version(), scenes }, null, 2) + "\n")
  console.log(scenes.length + " Checkbox touch scenes and " + scenes.flatMap(scene => scene.states).length + " states")
} finally {
  await browser?.close()
  await server.close()
}
