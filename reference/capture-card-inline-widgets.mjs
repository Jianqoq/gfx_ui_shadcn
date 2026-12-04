import assert from "node:assert/strict"
import { execFile } from "node:child_process"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { promisify } from "node:util"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const artifacts = path.join(repo, "artifacts", "card-atomic-inline")
const parts = ["card", "title", "description", "badge", "apply"]
const widths = [260, 172, 122]
// The reference keeps default Inter optical sizing. Fractional horizontal advance
// is the only residual difference allowed by this geometry regression.
const advanceDifference = {
  badge: { x: 0.7, width: 1 / 64 },
  apply: { x: 1 / 32, width: 1 / 64 },
}
const profiles = ["nova", "vega"].flatMap(style => [
  ...["light", "dark"].flatMap(mode =>
    ["ltr", "rtl"].map(direction => ({ style, mode, direction, links: false })),
  ),
  { style, mode: "light", direction: "ltr", links: true },
])
await fs.mkdir(artifacts, { recursive: true })
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-widgets"),
  optimizeDeps: { entries: [path.join(root, "card-inline-widgets.html")] },
  server: { port: 4385, strictPort: true },
})

function viewport(cardWidth) {
  return { width: cardWidth + 48, height: 280 }
}

async function capture(browser, profile) {
  const { style, mode, direction, links } = profile
  const name = [style, mode, direction, ...(links ? ["links"] : [])].join("-")
  const page = await browser.newPage({ viewport: viewport(widths[0]), deviceScaleFactor: 1 })
  try {
    const failures = []
    page.on("pageerror", error => failures.push(error.message))
    const search = new URLSearchParams({ style, mode, direction })
    if (links) search.set("links", "")
    await page.goto(`http://127.0.0.1:4385/card-inline-widgets.html?${search}`)
    const action = page.getByTestId("apply")
    await action.waitFor()
    await page.evaluate(() => document.fonts.ready)
    if (links) {
      await page.keyboard.press("Tab")
      assert.equal(await page.locator(":focus").getAttribute("href"), "#before")
    }
    await page.keyboard.press("Tab")
    const original = await action.elementHandle()
    assert.ok(original)
    await page.keyboard.press("Enter")
    await page.locator("main[data-activations='1']").waitFor()

    const measurements = []
    for (const width of widths) {
      await page.setViewportSize(viewport(width))
      assert.equal(await original.evaluate(node => node === document.activeElement), true)
      const boxes = await page.evaluate(ids => Object.fromEntries(ids.map(id => {
        const box = document.querySelector(`[data-testid="${id}"]`).getBoundingClientRect()
        const { x, y, width, height } = box
        return [id, { x, y, width, height }]
      })), parts)
      assert.equal(boxes.card.width, width)
      measurements.push({ width, measurements: boxes })
      await page.screenshot({ path: path.join(artifacts, `browser-${name}-${width}.png`) })
    }
    for (const control of ["badge", "apply"]) {
      const boxes = measurements.map(row => row.measurements[control])
      assert.ok(boxes[0].width > 25)
      assert.ok(boxes.every(box => box.width === boxes[0].width && box.height === boxes[0].height))
      assert.ok(boxes.at(-1).y > boxes[0].y)
    }
    await action.click()
    await page.locator("main[data-activations='2']").waitFor()
    if (links) {
      await page.keyboard.press("Tab")
      assert.equal(await page.locator(":focus").getAttribute("href"), "#after")
    }
    assert.deepEqual(failures, [])
    return { name, measurements }
  } finally {
    await page.close()
  }
}

async function captureNative() {
  const target = process.env.CARGO_TARGET_DIR ?? "target"
  const executable = path.resolve(repo, target, "release", "examples", "card_inline_widgets.exe")
  const run = promisify(execFile)
  for (const { style, mode, direction, links } of profiles) {
    const env = { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_DIRECTION: direction }
    if (links) env.SHADCN_INLINE_LINKS = "1"
    else delete env.SHADCN_INLINE_LINKS
    const { stdout } = await run(executable, [], { cwd: repo, env, windowsHide: true, timeout: 25_000 })
    console.log(stdout.trim())
  }
}

async function compareNative(scenes) {
  const roles = new Map(parts.map(part => [part, { x: 0, y: 0, width: 0, height: 0 }]))
  for (const { name, measurements } of scenes) {
    const native = JSON.parse(await fs.readFile(path.join(artifacts, `native-${name}.json`), "utf8"))
    assert.deepEqual(native.map(row => row.width), widths)
    for (const [index, browser] of measurements.entries()) {
      for (const part of parts) {
        const worst = roles.get(part)
        for (const axis of Object.keys(worst)) {
          const delta = Math.abs(native[index].measurements[part][axis] - browser.measurements[part][axis])
          const limit = advanceDifference[part]?.[axis] ?? 0
          assert.ok(delta <= limit, `${name}/${browser.width} ${part}.${axis} differs by ${delta}px (limit ${limit}px)`)
          worst[axis] = Math.max(worst[axis], delta)
        }
      }
    }
  }
  console.log("Maximum native/browser box deltas (CSS px)")
  console.table(Object.fromEntries(roles))
}

let browser
let captured
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const scenes = []
  for (const profile of profiles) scenes.push(await capture(browser, profile))
  const sources = Object.fromEntries(await Promise.all(
    ["card", "badge", "button"].map(async component => {
      const file = await fs.readFile(path.join(repo, `upstream/base/${component}.tsx`))
      return [component, createHash("sha256").update(file).digest("hex")]
    }),
  ))
  captured = { browser: browser.version(), sources, scenes }
  await fs.writeFile(path.join(artifacts, "browser-inline-widgets.json"), JSON.stringify(captured, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}

console.log(`Official Card inline widgets: ${captured.scenes.length} scenes and ${captured.scenes.length * widths.length} states`)
const nativeCapture = process.argv.includes("--capture-native")
if (nativeCapture) await captureNative()
if (nativeCapture || process.argv.includes("--compare-native")) await compareNative(captured.scenes)
