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
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/checkbox-paint"))
const exe = process.argv[3] && path.resolve(process.argv[3])
const caseFile = "tests/fixtures/checkbox-paint.json"
const cases = JSON.parse(await fs.readFile(path.join(repo, caseFile), "utf8"))
const run = promisify(execFile)
const port = 4418
const viewport = { width: 224, height: 124 }
const focus = "invalid-authored-checked"

async function hash(file) {
  return createHash("sha256").update(await fs.readFile(path.resolve(repo, file))).digest("hex")
}
async function hashes(files) {
  return Object.fromEntries(await Promise.all(files.map(async file => [file, await hash(file)])))
}

function url(style, mode) {
  return "http://127.0.0.1:" + port + "/checkbox-paint.html?style=" + style + "&mode=" + mode
}

async function snapshot(page) {
  return page.evaluate(ids => ids.map(id => {
    const node = document.querySelector('[data-testid="' + id + '"]')
    const css = getComputedStyle(node)
    const { x, y, width, height } = node.getBoundingClientRect()
    return { id, bounds: [x, y, width, height], checked: node.getAttribute("aria-checked"),
      dataChecked: node.getAttribute("data-checked"), focused: node.matches(":focus-visible"),
      fill: css.backgroundColor, border: css.borderTopColor, ink: css.color, shadow: css.boxShadow }
  }), cases.map(item => item.id))
}

async function capture(browser, style, mode, directory) {
  const page = await browser.newPage({ viewport, deviceScaleFactor: 1 })
  await page.goto(url(style, mode))
  await page.getByTestId("checked").waitFor()
  const rest = await snapshot(page)
  const byId = id => rest.find(item => item.id === id)
  assert.equal(byId("authored-checked").dataChecked, "true")
  assert.equal(byId("authored-unchecked").dataChecked, null)
  assert.equal(byId("invalid-authored-checked").dataChecked, "")
  assert.equal(byId("invalid-authored-unchecked").dataChecked, null)
  assert.equal(byId("mixed-checked").checked, "mixed")
  assert.equal(byId("ambient-mixed").ink, "rgb(35, 117, 151)")
  assert.notEqual(byId("ambient-selected").ink, "rgb(35, 117, 151)")
  await page.screenshot({ path: path.join(directory, "browser-rest.png") })

  await page.evaluate(() => {
    document.querySelector('[data-testid="authored-checked"]').setAttribute("data-checked", "false")
    for (const ambient of document.querySelectorAll("[data-ambient]")) ambient.style.color = "rgb(112, 62, 161)"
  })
  const live = await snapshot(page)
  assert.equal(live.find(item => item.id === "ambient-mixed").ink, "rgb(112, 62, 161)")
  await page.screenshot({ path: path.join(directory, "browser-live.png") })

  await page.getByTestId(focus).focus()
  const focused = await snapshot(page)
  assert.deepEqual(focused.filter(item => item.focused).map(item => item.id), [focus])
  await page.screenshot({ path: path.join(directory, "browser-focus.png") })
  await page.close()
  return { rest, live, focus: focused }
}

const server = await createServer({
  root: reference, configFile: path.join(reference, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["checkbox-paint.html"] },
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
  const browserSources = await hashes(["reference/checkbox-paint.html", "reference/checkbox-paint.tsx",
    "reference/capture-checkbox-paint.mjs", "reference/package-lock.json", "reference/generate.mjs",
    "reference/document-theme.ts", "upstream/base/checkbox.tsx", "upstream/build/shadcn-tailwind-4.23.0.css", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "upstream/themes.ts", caseFile])
  const nativeExecutable = exe && await hash(exe)
  const nativeSources = exe ? await hashes(["Cargo.lock", "src/checkbox.rs", "src/checkbox/root.rs",
    "src/checkbox/paint.rs", "src/checkable/skin.rs", "examples/checkbox_paint.rs",
    "tools/compare_checkbox_paint.py", caseFile]) : {}
  const scenes = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const directory = path.join(output, style + "-" + mode)
    await fs.mkdir(directory, { recursive: true })
    const web = await capture(browser, style, mode, directory)
    const scene = { style, mode, browser: web }
    scenes.push(scene)
    if (!exe) continue
    const { stdout, stderr } = await run(exe, [], {
      cwd: repo, timeout: 50000, windowsHide: true,
      env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_CHECKBOX_PAINT_ARTIFACTS: directory },
    })
    await fs.writeFile(path.join(directory, "native.log"), stdout + stderr)
    scene.native = JSON.parse(await fs.readFile(path.join(directory, "native.json"), "utf8"))
    for (const [phase, states] of Object.entries(web)) {
      assert.deepEqual(scene.native[phase], states.map(({ id, bounds, checked, focused }) =>
        ({ id, bounds, checked, focused })))
    }
  }
  const dense = await browser.newPage({ viewport, deviceScaleFactor: 4 })
  await dense.goto(url("nova", "light"))
  const checked = dense.getByTestId("checked")
  await checked.waitFor()
  await checked.screenshot({ path: path.join(output, "browser-checked-4x.png") })
  await dense.close()
  if (exe) assert.equal(await hash(exe), nativeExecutable)
  const report = { upstream, chromium: browser.version(), browserSources, nativeSources, nativeExecutable, scenes }
  await fs.writeFile(path.join(output, "browser.json"), JSON.stringify(report, null, 2) + "\n")
  console.log(exe ? scenes.length + " authored Checkbox paint profiles matched geometry and semantics" :
    scenes.length + " Chromium Checkbox paint profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
