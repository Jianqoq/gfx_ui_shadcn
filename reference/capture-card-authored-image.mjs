import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const artifacts = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/card-authored-image"))
const port = 4379
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(repo, "artifacts/card-authored-image-vite"),
  optimizeDeps: { entries: ["card-authored-image.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
const ids = ["card", "media", "header", "title", "description", "action", "details", "content", "footer", "done", "tail"]
const retained = ["card", "header", "details", "done", "tail"]
const phases = ["image", "other", "small-image", "small-other", "restored"]

async function capture(page, style, mode) {
  const errors = []
  page.on("pageerror", error => errors.push(error.message))
  await page.goto(`http://127.0.0.1:${port}/card-authored-image.html?style=${style}&mode=${mode}`)
  await page.getByTestId("card").waitFor()
  await page.evaluate(async () => {
    await document.fonts.ready
    await Promise.all([...document.images].map(image => image.decode()))
  })
  const owners = await Promise.all(retained.map(id => page.getByTestId(id).elementHandle()))
  const states = []
  for (const phase of phases) {
    if (phase !== "image") await page.getByTestId("cycle").click()
    const isImage = ["image", "small-image", "restored"].includes(phase)
    const small = phase.startsWith("small")
    const result = await page.evaluate(async ids => {
      await Promise.all([...document.images].map(image => image.decode()))
      const node = id => document.querySelector(`[data-testid="${id}"]`)
      const corners = id => {
        const computed = getComputedStyle(node(id))
        return ["borderTopLeftRadius", "borderTopRightRadius", "borderBottomRightRadius", "borderBottomLeftRadius"]
          .map(corner => parseFloat(computed[corner]))
      }
      const layout = Object.fromEntries(ids.map(id => {
        const { x, y, width, height } = node(id).getBoundingClientRect()
        return [id, [x, y, width, height]]
      }))
      return {
        layout, topPadding: parseFloat(getComputedStyle(node("card")).paddingTop),
        mediaTag: node("media").localName, mediaCorners: corners("media"), tailCorners: corners("tail"),
      }
    }, ids)
    const spacing = style === "nova" ? (small ? 12 : 16) : (small ? 16 : 24)
    assert.equal(result.topPadding, isImage ? 0 : spacing)
    assert.equal(result.mediaTag, isImage ? "img" : "div")
    assert.equal(await page.getByRole("img", { name: "Workspace cover" }).count(), isImage ? 1 : 0)
    assert.equal(await page.getByRole("img", { name: "Workspace footer" }).count(), 1)
    assert.deepEqual(result.mediaCorners, isImage ? [14, 14, 0, 0] : [0, 0, 0, 0])
    assert.deepEqual(result.tailCorners, [0, 0, 14, 14])
    for (let i = 0; i < owners.length; i++) {
      assert.ok(await owners[i].evaluate((node, id) => node === document.querySelector(`[data-testid="${id}"]`), retained[i]))
    }
    await page.mouse.move(350, 370)
    await page.screenshot({ path: path.join(artifacts, `browser-${style}-${mode}-${phase}.png`) })
    states.push({ phase, ...result })
  }
  assert.deepEqual(states.at(-1), { ...states[0], phase: "restored" })
  await page.getByTestId("cycle").focus()
  await page.keyboard.press("Tab")
  assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), "details")
  await page.keyboard.press("Space")
  await page.getByTestId("details").click()
  assert.equal(await page.getByTestId("opens").textContent(), "2")
  assert.deepEqual(errors, [])
  return { style, mode, states, activations: 2 }
}

let browser
try {
  await server.listen()
  await fs.mkdir(artifacts, { recursive: true })
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe" })
  const reports = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const page = await browser.newPage({ viewport: { width: 368, height: 384 }, deviceScaleFactor: 1 })
      reports.push(await capture(page, style, mode))
      await page.close()
    }
  }
  const inputs = ["reference/card-authored-image.html", "reference/card-authored-image.tsx",
    "reference/capture-card-authored-image.mjs", "reference/generate.mjs", "reference/package-lock.json",
    "assets/Inter.ttf", "upstream/base/card.tsx", "upstream/base/button.tsx",
    "upstream/styles/nova.css", "upstream/styles/vega.css", "upstream/themes.ts"]
  const sources = Object.fromEntries(await Promise.all(inputs.map(async name => [
    name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex"),
  ])))
  const { commit } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  await fs.writeFile(path.join(artifacts, "browser.json"), JSON.stringify({
    commit, browser: browser.version(), sources, reports,
  }, null, 2) + "\n")
  console.log("20 authored Card image/tag states and eight native browser activations verified")
} finally {
  await browser?.close()
  await server.close()
}
