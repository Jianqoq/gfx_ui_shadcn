import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "attachment.html"
const captureRaster = process.argv.includes("--capture-raster")
const compareNative = process.argv.includes("--compare-native")
const out = path.resolve(root, "../artifacts/attachment-media-svg")
const cases = ["h-default", "h-sm", "h-xs", "v-default", "v-sm", "v-xs"]
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-media-svg"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4254, strictPort: true },
})

async function run(page, style, mode) {
  await page.goto("http://127.0.0.1:4254/" + entry + "?style=" + style + "&mode=" + mode)
  await page.getByTestId("h-default-media").locator("svg").waitFor()
  await page.addStyleTag({ content: ".size-authored { width: 29px; height: 21px }" })
  for (const [orientation, defaultSize] of [["h", 16], ["v", 24]]) {
    for (const size of ["default", "sm", "xs"]) {
      const media = page.getByTestId(orientation + "-" + size + "-media")
      const measure = () => media.evaluate(element => {
        const child = element.querySelector("svg")
        const style = getComputedStyle(child)
        const { width, height } = child.getBoundingClientRect()
        return [width, height, style.pointerEvents, style.stroke === getComputedStyle(element).color]
      })
      const expected = size === "xs" ? 14 : defaultSize
      assert.deepEqual(await measure(), [expected, expected, "none", true])
      await media.evaluate(element => {
        const nested = document.createElement("div")
        const child = element.querySelector("svg")
        element.appendChild(nested).appendChild(child)
      })
      assert.deepEqual(await measure(), [expected, expected, "none", true])
      await media.evaluate(element => {
        const child = element.querySelector("svg")
        element.replaceChildren(child)
        child.classList.add("size-authored")
      })
      assert.deepEqual(await measure(), [size === "xs" ? 28 : 29, 21, "none", true])
    }
  }
}

async function raster(page, style, mode) {
  for (const composition of ["direct", "wrapped", "authored"]) {
    await page.goto("http://127.0.0.1:4254/" + entry + "?style=" + style + "&mode=" + mode)
    await page.getByTestId("h-default-media").locator("svg").waitFor()
    await page.addStyleTag({ content: ".size-authored { width: 29px; height: 21px }" })
    await page.evaluate(({ composition, cases }) => {
      for (const name of cases) {
        const media = document.querySelector('[data-testid="' + name + '-media"]')
        const icon = media.querySelector("svg")
        icon.innerHTML = '<path fill="currentColor" d="M4 4h16v16H4z"/>'
        if (composition === "wrapped") media.appendChild(document.createElement("div")).appendChild(icon)
        if (composition === "authored") icon.classList.add("size-authored")
      }
    }, { composition, cases })

    const prefix = style + "-" + mode + "-" + composition
    const result = []
    for (const [phase, state] of [["done", "done"], ["error", "error"], ["restored", "done"]]) {
      await page.evaluate(state => window.attachmentCommand("state:" + state), state)
      await page.locator('[data-testid="h-default"][data-state="' + state + '"]').waitFor()
      const frame = await page.screenshot({ path: path.join(out, prefix + "-browser-" + phase + ".png") })
      const rows = await page.evaluate(async ({ png, cases, phase }) => {
        const bytes = Uint8Array.from(atob(png), ch => ch.charCodeAt(0))
        const picture = await createImageBitmap(new Blob([bytes], { type: "image/png" }))
        const canvas = new OffscreenCanvas(picture.width, picture.height)
        const context = canvas.getContext("2d")
        context.drawImage(picture, 0, 0)
        return cases.map(name => {
          const svg = document.querySelector('[data-testid="' + name + '-media"] svg')
          const box = svg.getBoundingClientRect()
          const x = Math.floor(box.x + box.width / 2)
          const y = Math.floor(box.y + box.height / 2)
          const pixel = [...context.getImageData(x, y, 1, 1).data].slice(0, 3)
          return { case: name, phase, size: [box.width, box.height], pixel }
        })
      }, { png: frame.toString("base64"), cases, phase })
      result.push(...rows)
    }
    assert.deepEqual(result.slice(0, 6).map(r => r.pixel), result.slice(12).map(r => r.pixel))
    assert.notDeepEqual(result.slice(0, 6).map(r => r.pixel), result.slice(6, 12).map(r => r.pixel))
    await fs.writeFile(path.join(out, prefix + "-browser.json"), JSON.stringify(result, null, 2))
    if (compareNative) {
      const native = JSON.parse(await fs.readFile(path.join(out, prefix + ".json"), "utf8"))
      assert.equal(native.length, result.length)
      let maxDelta = 0
      for (let i = 0; i < result.length; i++) {
        const { pixel, ...geometry } = result[i]
        const { pixel: nativePixel, ...nativeGeometry } = native[i]
        assert.deepEqual(nativeGeometry, geometry)
        maxDelta = Math.max(maxDelta, ...pixel.map((value, j) => Math.abs(value - nativePixel[j])))
      }
      // Both images use the same sRGB theme, with sub-channel rounding in separate renderers.
      assert.ok(maxDelta <= 3, prefix + " max color-channel delta " + maxDelta)
      console.log(prefix, result.length + " native raster samples matched, max channel delta " + maxDelta)
    }
  }
}

if (captureRaster || compareNative) await fs.mkdir(out, { recursive: true })
await server.listen()
let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const page = await browser.newPage({ viewport: { width: 900, height: 900 }, reducedMotion: "reduce" })
      try {
        await run(page, style, mode)
        console.log(style, mode, "plain, wrapped and explicitly sized SVGs match 18 source cases")
        if (captureRaster || compareNative) await raster(page, style, mode)
      } finally {
        await page.close()
      }
    }
  }
} finally {
  await browser?.close()
  await server.close()
}
