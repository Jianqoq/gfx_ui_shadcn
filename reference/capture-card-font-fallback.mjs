import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { createHash } from "node:crypto"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const artifacts = path.join(repo, "artifacts", "card-font-fallback")
const opticalNone = process.argv.includes("--optical-none")
const scopeWindowLocale = process.argv.includes("--subtree-language") ? "en-US" : null
assert.ok(!scopeWindowLocale || !process.argv.includes("--platform-language"))
const platformLocale = process.argv.includes("--platform-language")
  ? JSON.parse(await fs.readFile(path.join(artifacts, "native-nova-light-latin.json"), "utf8")).locale
  : null
if (process.argv.includes("--platform-language")) assert.ok(platformLocale, "capture the native default locale first")
const captureName = ["browser", platformLocale && "platform", scopeWindowLocale && "subtree", opticalNone && "optical-none"].filter(Boolean).join("-")
const cases = JSON.parse(await fs.readFile(path.join(repo, "tests/fixtures/card-font-fallback-cases.json"), "utf8"))
await fs.mkdir(artifacts, { recursive: true })
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite"),
  optimizeDeps: { entries: [path.join(root, "card-font-fallback.html")] },
  server: { port: 4373, strictPort: true },
})

async function capture(page, cdp, sample, style, mode) {
  await page.goto(`http://127.0.0.1:4373/card-font-fallback.html?case=${sample.id}&style=${style}&mode=${mode}`)
  await page.getByTestId("card").waitFor()
  if (platformLocale) await page.evaluate(locale => { document.documentElement.lang = locale }, platformLocale)
  if (scopeWindowLocale) {
    await page.getByTestId("card").evaluate((card, { windowLocale, sampleLocale }) => {
      document.documentElement.lang = windowLocale
      card.lang = sampleLocale
    }, { windowLocale: scopeWindowLocale, sampleLocale: sample.lang })
  }
  await page.evaluate(() => document.fonts.ready)
  if (opticalNone) await page.evaluate(() => { document.body.style.fontOpticalSizing = "none" })

  const rows = await page.evaluate(() => ["title", "description"].map(part => {
    const node = document.querySelector(`[data-testid="${part}"]`)
    const range = document.createRange()
    range.selectNodeContents(node)
    const css = getComputedStyle(node)
    const bounds = node.getBoundingClientRect()
    return {
      part,
      fontSize: parseFloat(css.fontSize),
      lineHeight: parseFloat(css.lineHeight),
      weight: Number(css.fontWeight),
      family: css.fontFamily,
      advance: range.getBoundingClientRect().width,
      bounds: { x: bounds.x, y: bounds.y, width: bounds.width, height: bounds.height },
    }
  }))

  const { root } = await cdp.send("DOM.getDocument")
  for (const row of rows) {
    const { nodeId } = await cdp.send("DOM.querySelector", {
      nodeId: root.nodeId,
      selector: `[data-testid="${row.part}"]`,
    })
    const { fonts } = await cdp.send("CSS.getPlatformFontsForNode", { nodeId })
    row.fonts = fonts.map(font => ({
      family: font.familyName,
      postscript: font.postScriptName,
      glyphs: font.glyphCount,
    })).sort((a, b) => a.postscript.localeCompare(b.postscript))
    assert.ok(row.fonts.length, `no rendered font for ${sample.id} ${row.part}`)
  }
  await page.screenshot({ path: path.join(artifacts, `${captureName}-${style}-${mode}-${sample.id}.png`) })
  return {
    style, mode, id: sample.id, locale: platformLocale ?? sample.lang,
    ...(scopeWindowLocale ? { windowLocale: scopeWindowLocale } : {}),
    rows,
  }
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 460, height: 190 }, deviceScaleFactor: 1 })
  const cdp = await page.context().newCDPSession(page)
  await cdp.send("DOM.enable")
  await cdp.send("CSS.enable")
  const failures = []
  page.on("pageerror", error => failures.push(error.message))
  const scenes = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      for (const sample of cases) scenes.push(await capture(page, cdp, sample, style, mode))
    }
  }
  assert.deepEqual(failures, [])
  const source = await fs.readFile(path.join(repo, "upstream/base/card.tsx"))
  const result = {
    browser: browser.version(),
    platform: process.platform,
    ...(platformLocale ? { locale: platformLocale } : {}),
    source: createHash("sha256").update(source).digest("hex"),
    scenes,
  }
  await fs.writeFile(path.join(artifacts, `${captureName}.json`), JSON.stringify(result, null, 2) + "\n")
  console.log(`Official Card fallback: ${scenes.length} scenes and ${scenes.length * 2} rendered text runs`)
} finally {
  await browser?.close()
  await server.close()
}
