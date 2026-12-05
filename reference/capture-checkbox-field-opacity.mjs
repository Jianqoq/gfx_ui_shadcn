import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const output = path.resolve(process.argv[2])
const port = 4398
const ids = ["standalone", "field-a", "field-b", "legend", "body"]
const phases = ["initial", "checkbox", "switch", "button", "input", "fieldset", "restored"]
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["checkbox-field-opacity.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})

async function capture(browser, style, mode) {
  const page = await browser.newPage({ viewport: { width: 320, height: 192 }, deviceScaleFactor: 1 })
  try {
    await page.goto("http://127.0.0.1:" + port + "/checkbox-field-opacity.html?style=" + style + "&mode=" + mode)
    await page.getByTestId("body").waitFor()
    const directory = path.join(output, style + "-" + mode)
    await fs.mkdir(directory, { recursive: true })
    const rows = []
    for (const [index, phase] of phases.entries()) {
      if (index > 0) await page.getByTestId("next").click()
      const opacity = await page.evaluate(ids => ids.map(id => Number(
        getComputedStyle(document.querySelector('[data-testid="' + id + '"]')).opacity)), ids)
      const dim = index >= 1 && index <= 4 ? 0.5 : 1
      assert.deepEqual(opacity, [1, dim, dim, 1, phase === "fieldset" ? 0.5 : 1], style + "/" + mode + "/" + phase)
      const bounds = await Promise.all(ids.map(async id => {
        const { x, y, width, height } = await page.getByTestId(id).boundingBox()
        return [x, y, width, height]
      }))
      await page.screenshot({ animations: "disabled", path: path.join(directory, "browser-" + phase + ".png") })
      rows.push({ phase, bounds, opacity })
    }
    await fs.writeFile(path.join(directory, "browser.json"), JSON.stringify(rows, null, 2) + "\n")
  } finally {
    await page.close()
  }
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await capture(browser, style, mode)
  }
  const files = ["reference/checkbox-field-opacity.html", "reference/checkbox-field-opacity.tsx",
    "reference/capture-checkbox-field-opacity.mjs", "reference/document-theme.ts",
    "reference/generate.mjs", "reference/package-lock.json", "upstream/base/checkbox.tsx",
    "upstream/base/field.tsx", "upstream/base/button.tsx", "upstream/base/input.tsx",
    "upstream/base/switch.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css", "upstream/themes.ts"]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  const upstream = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8")).commit
  await fs.writeFile(path.join(output, "browser.json"), JSON.stringify({ upstream, chromium: browser.version(), sources }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}