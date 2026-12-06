import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const artifacts = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/button-font-raster"))
const port = 4352
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(repo, "artifacts/button-font-raster-vite"),
  optimizeDeps: {
    entries: ["button-font-raster.html"],
    include: ["react", "react-dom", "react-dom/client", "@base-ui/react/button"],
  },
  server: { host: "127.0.0.1", port, strictPort: true },
})
const files = [
  "assets/Inter.ttf", "upstream/base/button.tsx", "upstream/styles/nova.css",
  "upstream/styles/vega.css", "upstream/themes.ts", "reference/package-lock.json",
  "reference/button-font-raster.html", "reference/button-font-raster.tsx",
  "reference/capture-button-font-raster.mjs", "reference/generate.mjs", "reference/vite.config.mjs",
]

async function capture(page, style, mode, profile) {
  const errors = []
  page.on("pageerror", error => errors.push(error.message))
  const url = new URL(`http://127.0.0.1:${port}/button-font-raster.html`)
  url.search = new URLSearchParams({ style, mode })
  await page.goto(url.href)
  await page.getByTestId("fractional-lg-link").waitFor()
  await page.addStyleTag({ content: "* { transition-duration: 0s !important; }" })
  await page.evaluate(() => document.fonts.ready)
  const samples = await page.evaluate(() => {
    const canvas = document.createElement("canvas")
    const pixel = canvas.getContext("2d")
    const rgba = (...fills) => {
      pixel.clearRect(0, 0, 1, 1)
      for (const fill of fills) {
        pixel.fillStyle = fill
        pixel.fillRect(0, 0, 1, 1)
      }
      return Array.from(pixel.getImageData(0, 0, 1, 1).data)
    }
    const box = node => {
      const { x, y, width, height } = node.getBoundingClientRect()
      return { x, y, width, height }
    }
    const sceneColor = getComputedStyle(document.querySelector("main")).backgroundColor
    return [...document.querySelectorAll("button[data-testid]")].map(button => {
      const label = button.querySelector("[data-ink]")
      const css = getComputedStyle(label)
      return {
        id: button.dataset.testid, root: box(button), label: box(label),
        text: label.textContent, family: css.fontFamily, size: parseFloat(css.fontSize),
        lineHeight: parseFloat(css.lineHeight), weight: Number(css.fontWeight),
        foreground: rgba(css.color),
        background: rgba(sceneColor, getComputedStyle(button).backgroundColor),
      }
    })
  })
  assert.deepEqual(errors, [])
  assert.equal(samples.length, 48)
  assert.equal(new Set(samples.map(sample => sample.id)).size, samples.length)
  const name = path.join(artifacts, `${profile}-${style}-${mode}`)
  await page.screenshot({ path: name + ".png" })
  await fs.writeFile(name + ".json", JSON.stringify({ style, mode, profile, samples }, null, 2) + "\n")
}

try {
  await server.listen()
  await fs.mkdir(artifacts, { recursive: true })
  const versions = {}
  const profiles = [
    ["browser-default", []],
    ["browser-gray", ["--disable-lcd-text"]],
    ["browser-raw", ["--disable-lcd-text", "--text-gamma=1.0", "--text-contrast=0.0"]],
  ]
  for (const [profile, args] of profiles) {
    const browser = await chromium.launch({
      executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
      args,
    })
    try {
      versions[profile] = { version: await browser.version(), args }
      for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
        const page = await browser.newPage({ viewport: { width: 900, height: 440 }, deviceScaleFactor: 1 })
        await capture(page, style, mode, profile)
        await page.close()
      }
    } finally {
      await browser.close()
    }
  }
  assert.equal(new Set(Object.values(versions).map(profile => profile.version)).size, 1)
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  const metadata = { versions, sources }
  await fs.writeFile(path.join(artifacts, "browser-provenance.json"), JSON.stringify(metadata, null, 2) + "\n")
  console.log("576 stock, grayscale and raw-mask Chromium Button labels captured")
} finally {
  await server.close()
}
