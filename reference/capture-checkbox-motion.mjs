import assert from "node:assert/strict"
import { execFile } from "node:child_process"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { promisify } from "node:util"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const reference = import.meta.dirname
const repo = path.dirname(reference)
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/checkbox-motion"))
const exe = process.argv[3] && path.resolve(process.argv[3])
const times = [0, 75, 150]
const port = 4398
const run = promisify(execFile)

async function hash(file) {
  return createHash("sha256").update(await fs.readFile(path.resolve(repo, file))).digest("hex")
}

async function hashes(files) {
  return Object.fromEntries(await Promise.all(files.map(async file => [file, await hash(file)])))
}

async function capture(page, style, mode, directory) {
  const url = new URL("http://127.0.0.1:" + port + "/checkbox-surface.html")
  url.search = new URLSearchParams({ style, mode })
  await page.goto(url.href)
  const subject = page.getByTestId("primary")
  await subject.waitFor()
  const bounds = await subject.boundingBox()
  const phases = []
  for (const phase of ["toggle", "focus"]) {
    if (phase === "toggle") {
      await subject.click()
    } else {
      await page.getByTestId("read-only").focus()
      await page.keyboard.press("Shift+Tab")
    }
    const properties = await subject.evaluate(node => {
      getComputedStyle(node).boxShadow
      window.checkboxTransitions = node.getAnimations()
      for (const animation of window.checkboxTransitions) animation.pause()
      return window.checkboxTransitions.map(animation => ({
        property: animation.transitionProperty,
        ...animation.effect.getTiming(),
      })).sort((a, b) => a.property.localeCompare(b.property))
    })
    const borderProperties = ["border-bottom-color", "border-left-color", "border-right-color", "border-top-color"]
    const expected = style === "nova"
      ? phase === "toggle" ? ["background-color", ...borderProperties, "color"] : borderProperties
      : phase === "toggle" ? [] : ["box-shadow"]
    assert.deepEqual(properties.map(property => property.property), expected)
    assert.ok(properties.every(property => property.duration === 150 &&
      property.easing === "cubic-bezier(0.4, 0, 0.2, 1)"))
    const frames = []
    for (const ms of times) {
      const frame = await subject.evaluate((node, ms) => {
        for (const animation of window.checkboxTransitions) animation.currentTime = ms
        const css = getComputedStyle(node)
        return {
          ms, checked: node.getAttribute("aria-checked"), focused: node.matches(":focus-visible"),
          fill: css.backgroundColor, border: css.borderTopColor, ink: css.color, shadow: css.boxShadow,
        }
      }, ms)
      assert.equal(frame.checked, "true")
      assert.equal(frame.focused, phase === "focus")
      const clip = { x: bounds.x - 4, y: bounds.y - 4, width: 24, height: 24 }
      await page.screenshot({ path: path.join(directory, ["browser", phase, ms].join("-") + ".png"), clip })
      frames.push(frame)
    }
    phases.push({ phase, properties, frames })
  }
  return phases
}

const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["checkbox-surface.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})
let browser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const browserSources = await hashes(["reference/checkbox-surface.html", "reference/checkbox-surface.tsx",
    "reference/capture-checkbox-motion.mjs", "reference/package-lock.json", "reference/generate.mjs",
    "reference/document-theme.ts", "upstream/base/checkbox.tsx", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "upstream/themes.ts"])
  const nativeSources = exe ? await hashes(["Cargo.lock", "src/checkbox.rs", "src/checkable/skin.rs",
    "src/motion.rs", "src/motion/shadows.rs", "examples/checkbox_motion.rs", "tools/compare_checkbox_motion.py",
    "src/checkbox/motion_tests.rs"]) : {}
  const nativeExecutable = exe && await hash(exe)
  const scenes = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const directory = path.join(output, style + "-" + mode)
    await fs.mkdir(directory, { recursive: true })
    const page = await browser.newPage({ viewport: { width: 240, height: 132 }, deviceScaleFactor: 1 })
    const phases = await capture(page, style, mode, directory)
    await page.close()
    scenes.push({ style, mode, phases })
    if (!exe) continue
    const { stdout, stderr } = await run(exe, [], {
      cwd: repo, timeout: 50000, windowsHide: true,
      env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_CHECKBOX_MOTION_ARTIFACTS: directory },
    })
    await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
  }
  if (exe) assert.equal(await hash(exe), nativeExecutable)
  const report = { upstream, chromium: browser.version(), browserSources, nativeSources, nativeExecutable, scenes }
  await fs.writeFile(path.join(output, "browser.json"), JSON.stringify(report, null, 2) + "\n")
  console.log("Captured " + scenes.length + " Chromium scenes" + (exe ? " and their native Motion frames" : ""))
} finally {
  await browser?.close()
  await server.close()
}
