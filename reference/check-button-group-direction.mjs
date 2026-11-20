// Capture the measured direction and physical CSS-join rules from the installed source.
import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const capture = process.argv.includes("--capture")
const artifacts = path.resolve(root, "../artifacts")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-button-group-direction"),
  optimizeDeps: { entries: [path.join(root, "button-group-direction.html")] },
  server: { port: 4341, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 480, height: 320 } })
  if (capture) await fs.mkdir(artifacts, { recursive: true })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const orientation of ["horizontal", "vertical"]) {
    await page.goto("http://127.0.0.1:4341/button-group-direction.html?" + new URLSearchParams({ style, mode, orientation }))
    await page.locator("[data-group=local]").waitFor()
    await page.evaluate(() => document.fonts.ready)
    const states = []
    for (const direction of ["ltr", "rtl", "ltr"]) {
      const groups = await page.evaluate(direction => {
        document.documentElement.dir = direction
        return Array.from(document.querySelectorAll("[data-group]"), group => {
          const origin = group.getBoundingClientRect()
          return {
            name: group.dataset.group,
            direction: getComputedStyle(group).direction,
            members: Array.from(group.querySelectorAll("[data-member]"), item => {
              const box = item.getBoundingClientRect()
              const css = getComputedStyle(item)
              return {
                name: item.dataset.member,
                bounds: [box.x - origin.x, box.y - origin.y, box.width, box.height],
                radii: [css.borderTopLeftRadius, css.borderTopRightRadius, css.borderBottomRightRadius, css.borderBottomLeftRadius].map(parseFloat),
                borders: [css.borderTopWidth, css.borderRightWidth, css.borderBottomWidth, css.borderLeftWidth].map(parseFloat),
              }
            }),
          }
        })
      }, direction)
      for (const group of groups) {
        const reversed = orientation === "horizontal" && direction === "rtl" && group.name === "inherited"
        const axis = orientation === "horizontal" ? 0 : 1
        const coords = group.members.map(member => member.bounds[axis])
        assert.ok(coords.slice(1).every((value, index) => reversed ? coords[index] > value : coords[index] < value))
      }
      if (direction === "rtl" && capture) {
        await page.screenshot({ path: path.join(artifacts, "browser-button-group-direction-" + style + "-" + mode + "-" + orientation + ".png") })
      }
      states.push({ direction, groups })
    }
    const [initial, rtl, restored] = states
    assert.deepEqual(initial, restored)
    assert.deepEqual(initial.groups[1], rtl.groups[1])
    assert.deepEqual(initial.groups[0].members.map(({ radii, borders }) => [radii, borders]),
      rtl.groups[0].members.map(({ radii, borders }) => [radii, borders]))
    profiles.push({ style, mode, orientation, states })
  }
  const sources = {}
  for (const file of ["upstream/base/button-group.tsx", "upstream/base/button.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css"]) {
    sources[file] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", file))).digest("hex")
  }
  await fs.writeFile(path.resolve(root, "../tests/fixtures/button-group-direction-browser.json"), JSON.stringify({ sources, profiles }, null, 2) + "\n")
  console.log("ButtonGroup:", profiles.length, "direction profiles,", profiles.length * 3 * 6, "browser member states")
} finally {
  await browser?.close()
  await server.close()
}
