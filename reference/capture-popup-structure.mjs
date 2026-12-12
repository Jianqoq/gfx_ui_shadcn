import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["popup-structure.html"], include: ["@base-ui/react"] },
  server: { host: "127.0.0.1", port: 4363, strictPort: true, watch: null, ws: false }
})
const reports = {}
const profiles = []
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe"
  })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ reducedMotion: "reduce", viewport: { width: 960, height: 720 } })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    for (const kind of ["dialog", "sheet", "alert"]) {
      const url = new URL("http://127.0.0.1:4363/popup-structure.html")
      url.search = new URLSearchParams({ kind, style, mode })
      await page.goto(url.toString(), { waitUntil: "networkidle" })
      await page.getByTestId("popup").waitFor()
      const report = {}
      const variants = kind === "sheet" ? ["right", "left", "bottom", "top"] : kind === "alert" ? ["default", "sm"] : ["default"]
      for (const variant of variants) {
        const cases = kind === "alert" ? ["none", "native", "removed", "custom", "sibling", "portal"] : ["none"]
        report[variant] = {}
        for (const media of cases) {
          const sample = await page.evaluate(({ media, variant }) => {
            window.renderCase(media, variant)
            const find = name => document.querySelector('[data-testid="' + name + '"]')
            const popup = find("popup")
            const portal = popup.closest('[data-slot$="-portal"]')
            const overlay = portal.querySelector('[data-slot$="-overlay"]')
            const slot = node => node?.dataset.slot ?? null
            const header = getComputedStyle(find("header"))
            return {
              slots: { portal: slot(portal), overlay: slot(overlay), content: slot(popup),
                ...Object.fromEntries(["header", "title", "description", "footer", "media"].map(k => [k, slot(find(k))])) },
              size: popup.dataset.size ?? null, side: popup.dataset.side ?? null,
              columnGap: parseFloat(header.columnGap), titleColumn: getComputedStyle(find("title")).gridColumnStart
            }
          }, { media, variant })
          assert.ok(sample.slots.overlay && sample.slots.portal)
          report[variant][media] = sample
        }
        if (kind === "alert") {
          const { none, native, removed, custom, sibling, portal } = report[variant]
          assert.deepEqual(custom, native)
          assert.deepEqual(removed, none)
          assert.equal(sibling.columnGap, none.columnGap)
          assert.equal(sibling.titleColumn, native.titleColumn)
          assert.equal(portal.titleColumn, none.titleColumn)
          assert.equal(portal.columnGap, none.columnGap)
          assert.notEqual(native.columnGap, none.columnGap)
        }
      }
      const key = style + "/" + kind
      reports[key] ??= report
      assert.deepEqual(report, reports[key])
    }
    assert.deepEqual(errors, [])
    profiles.push(style + "/" + mode)
    console.log(style, mode, "Dialog, Sheet and Alert Dialog verified")
    await page.close()
  }
  const files = [
    ...["dialog", "alert-dialog", "sheet"].map(name => "upstream/base/" + name + ".tsx"),
    "upstream/styles/nova.css", "upstream/styles/vega.css", "reference/popup-structure.html",
    "reference/popup-structure.tsx", "reference/capture-popup-structure.mjs", "reference/document-theme.ts"
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async name =>
    [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/popup-structure-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, profiles, reports }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
