import assert from "node:assert/strict"
import {createHash} from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import {chromium} from "playwright-core"
import {createServer} from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const output = path.join(root, "../artifacts")
const dependency = "reference/resizable-deps/node_modules/react-resizable-panels/dist/react-resizable-panels.js"
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-resizable-cursor"),
  optimizeDeps: {entries: ["resizable.html"], include: ["react", "react-dom/client", "react-resizable-panels"]},
  resolve: {alias: {"react-resizable-panels": path.join(root, "..", dependency)}},
  server: {port: 4262, strictPort: true},
})

async function exercise(page, {orientation, edges}) {
  const vertical = orientation === "vertical"
  const [high, low] = vertical ? [328, 20] : [608, 20]
  const track = async () => {
    const node = await page.getByTestId(edges ? "primary" : "first").boundingBox()
    return edges ? [node.x + node.width, node.y + 46] : [node.x + node.width / 2, node.y + node.height / 2]
  }
  const phases = []
  const capture = async phase => {
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(resolve)))
    const reading = await page.evaluate(() => ({
      cursor: getComputedStyle(document.body).cursor,
      layout: window.resizable.group.current.getLayout(),
    }))
    phases.push({phase, ...reading})
  }
  const grip = await track()
  const axis = vertical ? grip[1] : grip[0]
  const move = (position, cross = 0) => vertical
    ? page.mouse.move(grip[0] + cross, position)
    : page.mouse.move(position, grip[1] + cross)

  await page.mouse.move(...grip)
  await capture("hover")
  await page.mouse.down()
  await move(high)
  await capture("reached-high")
  await move(high + 8)
  await capture("blocked-high")
  await move(high + 8, 12)
  await capture("perpendicular")
  await move(axis + 10)
  await capture("reversed")
  await move(low)
  await capture("reached-low")
  await move(low - 8)
  await capture("blocked-low")
  await page.mouse.up()
  await capture("released")
  await page.mouse.move(...await track())
  await capture("hover-again")
  await page.evaluate(() => window.resizable.setDisabled(true))
  const [x, y] = await track()
  await page.mouse.move(x + 2, y + 2)
  await capture("disabled")

  const both = vertical ? "ns-resize" : "ew-resize"
  assert.deepEqual(phases.map(phase => phase.cursor), [both, both, vertical ? "n-resize" : "w-resize",
    vertical ? "n-resize" : "w-resize", both, both, vertical ? "s-resize" : "e-resize", "auto", both, "auto"])
  return phases
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({channel: "chrome", headless: true})
  const scenes = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      for (const [orientation, direction, edges] of [["horizontal", "ltr", false], ["vertical", "ltr", false],
        ["horizontal", "rtl", false], ["horizontal", "ltr", true]]) {
        const page = await browser.newPage({viewport: {width: 640, height: 360}})
        try {
          const query = new URLSearchParams({style, mode, orientation, direction, edges})
          await page.goto(`http://127.0.0.1:4262/resizable.html?${query}`, {waitUntil: "networkidle"})
          await page.waitForFunction(() => window.resizable?.group.current?.getLayout().last !== undefined)
          scenes.push({style, mode, orientation, direction, edges, phases: await exercise(page, {orientation, edges})})
        } finally {
          await page.close()
        }
      }
    }
  }
  const sourcePaths = ["upstream/base/resizable.tsx", "reference/resizable.tsx", "reference/capture-resizable-cursor.mjs",
    "reference/resizable-deps/package-lock.json", dependency]
  const sources = Object.fromEntries(await Promise.all(sourcePaths.map(async name => {
    const bytes = await fs.readFile(path.join(root, "..", name))
    return [name, createHash("sha256").update(bytes).digest("hex")]
  })))
  await fs.writeFile(path.join(output, "browser-resizable-cursor.json"),
    JSON.stringify({browser: browser.version(), sources, scenes}, null, 2) + "\n")
  console.log(`${scenes.length} Chromium cursor profiles`)
} finally {
  await browser?.close()
  await server.close()
}
