import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "attachment-spinner.html"
const compareNative = process.argv.includes("--compare-native")
const output = path.resolve(root, "../artifacts/attachment-media-spinner")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-media-spinner"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4255, strictPort: true },
})

async function run(page, style, mode, composition) {
  const query = new URLSearchParams({ style, mode, composition })
  await page.goto("http://127.0.0.1:4255/" + entry + "?" + query)
  const expected = {
    direct: { h: [16, 16], v: [24, 24] },
    wrapped: { h: [16, 16], v: [16, 16] },
    authored: { h: [18, 20], v: [24, 24] },
  }
  const rows = []
  for (const orientation of ["h", "v"]) {
    for (const size of ["default", "sm", "xs"]) {
      const name = orientation + "-" + size
      const spinner = page.getByTestId(name).getByRole("status", { name: "Loading", exact: true })
      const bounds = await spinner.evaluate(element => {
        const box = getComputedStyle(element)
        return [parseFloat(box.width), parseFloat(box.height)]
      })
      assert.deepEqual(bounds, expected[composition][orientation], name)
      rows.push({ case: name, size: bounds })
    }
  }
  const prefix = style + "-" + mode + "-" + composition
  if (compareNative) {
    const native = JSON.parse(await fs.readFile(path.join(output, prefix + ".json"), "utf8"))
    assert.deepEqual(native, rows, prefix)
  }
  console.log(prefix, rows.length + (compareNative ? " native sizes matched" : " official sizes verified"))
}

await server.listen()
let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ reducedMotion: "reduce" })
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      for (const composition of ["direct", "wrapped", "authored"]) {
        await run(page, style, mode, composition)
      }
    }
  }
} finally {
  await browser?.close()
  await server.close()
}
