import assert from "node:assert/strict"
import { spawn } from "node:child_process"
import { randomUUID } from "node:crypto"
import { readFile } from "node:fs/promises"
import path from "node:path"
import { createInterface } from "node:readline"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const repo = path.resolve(import.meta.dirname, "..")
const fixture = JSON.parse(await readFile(path.join(repo, "tests/fixtures/select-touch-sequence.json"), "utf-8"))
const executablePath = process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe"
const entry = "select-source-parts.html"
const server = await createServer({
  root: import.meta.dirname,
  configLoader: "runner",
  cacheDir: path.join(repo, "artifacts/.vite-select-source-parts"),
  optimizeDeps: { entries: [entry], include: ["@base-ui/react/select"] },
  server: { host: "127.0.0.1", port: 0, watch: null, ws: false },
})

async function capture(page, origin, frames, read) {
  const title = `Select contact fixture ${randomUUID()}`
  await page.evaluate(title => { document.title = title }, title)
  await page.bringToFront()
  const child = spawn("pwsh", [
    "-NoProfile", "-NonInteractive", "-File", path.join(repo, "tools/capture_browser_touch_frames.ps1"),
    "-Title", title, "-ProcessName", path.parse(executablePath).name,
  ], { windowsHide: true, stdio: ["pipe", "pipe", "pipe"], timeout: 20000 })
  const exited = new Promise((resolve, reject) => { child.once("close", resolve); child.once("error", reject) })
  let errors = ""
  child.stderr.setEncoding("utf8").on("data", data => { errors += data })
  child.stdin.on("error", () => {})
  child.stdin.write(JSON.stringify({ origin, frames }) + "\n")
  const samples = []
  try {
    for await (const line of createInterface({ input: child.stdout })) {
      assert.equal(line, "sample")
      samples.push(await read())
      child.stdin.write("next\n")
    }
  } finally {
    child.stdin.end()
  }
  assert.equal(await exited, 0, errors)
  assert.equal(samples.length, frames.length)
  return samples
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({ executablePath, headless: false, args: [
    "--touch-events=enabled", "--force-renderer-accessibility",
    "--disable-features=ResamplingScrollEvents,ResampleScrollEventsForFling",
  ] })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 860, height: 520 } })
    const trigger = page.locator('[data-slot="select-trigger"]')
    const popup = page.locator('[data-slot="select-content"]')
    const read = () => popup.evaluate(node => node.scrollTop)
    const params = new URLSearchParams({ style, mode, case: "scroll", value: "option-25" })
    await page.goto(new URL(`${entry}?${params}`, server.resolvedUrls.local[0]).href)
    await page.getByTestId(`${mode}-scroll-case`).evaluate(node => {
      document.documentElement.style.overflow = "hidden"
      Object.assign(node.style, { position: "absolute", left: "120px", top: "76px" })
    })
    const t = await trigger.boundingBox()
    await capture(page, [t.x + t.width / 2, t.y + t.height / 2], [[[0, 0, 0]]], () => trigger.textContent())
    await popup.waitFor()
    const p = await popup.boundingBox()
    const samples = await capture(page, [p.x + p.width / 2, p.y + 220], fixture.frames, read)
    const measured = fixture.checkpoints.map(([before, after, expected]) => {
      const delta = samples[after] - samples[before]
      assert.ok(Math.abs(delta - expected) <= 1, `${style}/${mode} sample ${before} to ${after}: ${samples}`)
      return delta
    })
    assert.equal(await read(), samples.at(-1), "the quiet multi-touch release preserves the final offset")
    assert.equal(await trigger.getAttribute("aria-expanded"), "true")
    assert.equal(await trigger.locator('[data-slot="select-value"]').textContent(), "Option 25")
    console.log(`${style}/${mode} Chromium ${browser.version()}: contact deltas ${measured.join(", ")}`)
    await page.context().close()
  }
} finally {
  await browser?.close()
  await server.close()
}
