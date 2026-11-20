import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const nativeArg = process.argv.indexOf("--native-logs")
const nativeLogs = nativeArg === -1 ? null : process.argv[nativeArg + 1]
assert(nativeArg === -1 || nativeLogs, "Pass a DX12 capture log prefix")
const root = import.meta.dirname
const entry = "attachment.html"
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-authored-outline"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4283, strictPort: true },
})
await server.listen()

const cases = [
  { name: "default", surface: "", middle: h => [0, h - 1] },
  { name: "asymmetric", surface: "border-radius:12px 6px 2px 16px", middle: h => [0, h - 1], corner: [5, 10] },
  { name: "border", surface: "border-radius:12px 6px 2px 16px;border:3px solid #96a7c1", middle: h => [0, 1, h - 2, h - 1] },
  { name: "outside", surface: "outline-offset:3px", middle: () => [], noCorner: true },
  { name: "inside", surface: "outline-offset:-4px", middle: (h, mode) => mode === "dark" ? [2, 3, h - 4, h - 3] : [3, h - 4] },
  { name: "attachment", surface: "outline-offset:-12px", middle: () => [], noCorner: true },
  { name: "in-flow", surface: "outline-offset:-12px", child: "", middle: h => [10, 11, 12, h - 13, h - 12, h - 11] },
  { name: "positioned", surface: "outline-offset:-12px", child: "position:relative", middle: () => [], noCorner: true },
  { name: "positive-stack", surface: "outline-offset:-12px", child: "position:relative;z-index:5", middle: () => [], noCorner: true },
  { name: "negative-stack", surface: "outline-offset:-12px", child: "position:relative;z-index:-1", middle: h => [10, 11, 12, h - 13, h - 12, h - 11] },
]

async function capture(page, group, recipe) {
  await group.evaluate((group, { surface, child }) => {
    group.style.cssText += ";" + surface
    if (child !== undefined) {
      group.replaceChildren(...Array.from({ length: 3 }, () => {
        const item = document.createElement("div")
        item.dataset.slot = "attachment"
        item.style.cssText = "height:42px;width:264px;background:rgb(232,43,121);" + child
        return item
      }))
    }
    const trigger = document.createElement("button")
    trigger.id = "before-authored-outline"
    trigger.textContent = "Before"
    Object.assign(trigger.style, { position: "absolute", left: 0, top: 0 })
    group.before(trigger)
  }, { surface: recipe.surface, child: recipe.child })
  await page.locator("#before-authored-outline").focus()
  const before = (await page.screenshot()).toString("base64")
  await page.keyboard.press("Tab")
  const after = (await page.screenshot()).toString("base64")
  return group.evaluate(async (group, { before, after }) => {
    if (document.activeElement !== group || !group.matches(":focus-visible")) {
      throw new Error("Expected the actual scrollable Group to own visible focus")
    }
    const read = async png => {
      const image = new Image()
      image.src = "data:image/png;base64," + png
      await image.decode()
      const canvas = document.createElement("canvas")
      canvas.width = image.width
      canvas.height = image.height
      const context = canvas.getContext("2d")
      context.drawImage(image, 0, 0)
      return context
    }
    const [blurred, focused] = await Promise.all([read(before), read(after)])
    const bounds = group.getBoundingClientRect()
    const x = Math.round(bounds.x)
    const y = Math.round(bounds.y)
    const width = Math.round(bounds.right) - x
    const height = Math.round(bounds.bottom) - y
    const changed = (left, top, w, h) => {
      const a = blurred.getImageData(left, top, w, h).data
      const b = focused.getImageData(left, top, w, h).data
      const points = []
      for (let row = 0; row < h; row++) for (let col = 0; col < w; col++) {
        const i = 4 * (row * w + col)
        const difference = Math.max(...[0, 1, 2].map(c => Math.abs(a[i + c] - b[i + c])))
        // Filter the low channel deltas from re-compositing an unchanged antialiased edge.
        if (difference > 4) {
          points.push([left + col - x, top + row - y])
        }
      }
      return points
    }
    const red = (left, width) =>
      Array.from(focused.getImageData(left, y, width, 1).data.filter((_, index) => index % 4 === 0))
    const cornerTopRed = red(x, 19)
    const [middleTopRed] = red(x + Math.floor(width / 2), 1)
    return {
      height,
      middle: changed(x + Math.floor(width / 2), y - 2, 1, height + 4).map(([, y]) => y),
      corner: changed(x - 2, y - 2, 21, 23),
      cornerTopRed,
      cornerOverbright: cornerTopRed.some(value => value > middleTopRed + 4),
    }
  }, { before, after })
}

let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 900, height: 900 }, reducedMotion: "reduce" })
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      for (const recipe of cases) {
        await page.goto("http://127.0.0.1:4283/" + entry + "?style=" + style + "&mode=" + mode)
        const { height, middle, corner, cornerOverbright, cornerTopRed } = await capture(page, page.getByTestId("group"), recipe)
        const caseName = [style, mode, recipe.name].join(" ")
        assert.deepEqual(middle, recipe.middle(height, mode), caseName)
        if (recipe.noCorner) assert.deepEqual(corner, [], caseName)
        if (recipe.corner) {
          // The edge fade masks the white outside band at the authored rounded corner.
          if (mode === "dark") assert.equal(cornerOverbright, false, caseName)
          const row = corner.filter(([, y]) => y === 0)
          assert(row.length > 0 && row[0][0] >= recipe.corner[0] && row[0][0] <= recipe.corner[1], caseName)
        }
        const cornerProfile = recipe.corner && mode === "dark" ? cornerTopRed : undefined
        let maximumChannelError
        if (nativeLogs && cornerProfile) {
          const log = await fs.readFile(nativeLogs + "-" + style + "-" + mode + "-asymmetric.log", "utf8")
          const capture = /^Asymmetric dark corner red: ([^\r\n]+)$/m.exec(log)
          assert(capture, "Missing native corner samples in " + caseName)
          const actual = JSON.parse(capture[1])
          assert.equal(actual.length, cornerProfile.length, caseName)
          maximumChannelError = Math.max(...actual.map((v, i) => Math.abs(v - cornerProfile[i])))
          // Both renderers use the same clipping geometry. Their curve coverage differs at 1×.
          assert(maximumChannelError <= 16, caseName + " dark corner coverage: " + maximumChannelError)
        }
        console.log(caseName, JSON.stringify({ height, middle, cornerChanges: corner.length, cornerProfile, maximumChannelError }))
      }
    }
  }
} finally {
  await browser?.close()
  await server.close()
}
