import assert from "node:assert/strict"
import {execFile} from "node:child_process"
import {createHash} from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import {promisify} from "node:util"
import {chromium} from "playwright-core"
import {createServer} from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const output = path.join(root, "../artifacts")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, "progress-accessibility-vite"),
  optimizeDeps: {entries: ["progress-parts.html"], include: ["@base-ui/react/progress"]},
  server: {port: 4260, strictPort: true},
})
const phases = ["initial", "updated", "indeterminate", "negative-zero"]
const labels = {basic: "Transfer", custom: "Objects", inner: "Inner", rtl: "RTL transfer"}
const executablePath = process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe"
const includeUia = process.argv.includes("--uia")

async function reading(page, cdp, id) {
  const {root} = await cdp.send("DOM.getDocument")
  const {nodeId} = await cdp.send("DOM.querySelector", {nodeId: root.nodeId, selector: `[data-testid=${id}]`})
  const {nodes: [node]} = await cdp.send("Accessibility.getPartialAXTree", {nodeId, fetchRelatives: false})
  const properties = Object.fromEntries(node.properties.map(({name, value}) => [name, value.value]))
  const authored = await page.getByTestId(id).evaluate(element => ({
    name: element.getAttribute("aria-labelledby"),
    text: element.getAttribute("aria-valuetext"),
    raw: element.getAttribute("aria-valuenow"),
    tabIndex: element.tabIndex,
  }))
  assert.equal(node.ignored, false)
  assert.equal(node.role.value, "progressbar")
  assert.equal(node.name.value, labels[id])
  assert.equal(authored.tabIndex, -1)
  assert.ok(authored.name)
  const value = node.value?.value ?? null
  assert.equal(value, authored.raw === null ? null : Number(authored.raw))
  return {id, name: node.name.value, value, valueText: authored.text, axValueText: properties.valuetext ?? null,
    min: properties.valuemin ?? null, max: properties.valuemax ?? null}
}

async function windowsSample(expected) {
  const hosted = await chromium.launchServer({executablePath, headless: false,
    args: ["--force-renderer-accessibility", "--enable-features=UiaProvider"]})
  try {
    const browser = await chromium.connect(hosted.wsEndpoint())
    const page = await browser.newPage({viewport: {width: 840, height: 600}})
    await page.goto("http://127.0.0.1:4260/progress-parts.html?style=nova&mode=light", {waitUntil: "networkidle"})
    await page.bringToFront()
    const sample = []
    for (const [index, phase] of phases.entries()) {
      if (index) await page.locator("#advance").click()
      await page.waitForFunction(phase => document.querySelector("main").dataset.phase === phase, phase)
      const args = ["-NoProfile", "-File", path.join(root, "../tools/capture_progress_uia.ps1"),
        "-BrowserProcessId", String(hosted.process().pid)]
      const {stdout} = await promisify(execFile)("pwsh.exe", args, {timeout: 16000})
      const observed = JSON.parse(stdout)
      const control = expected.readings[index].controls.find(control => control.id === "basic")
      assert.equal(observed.name, control.name)
      assert.equal(observed.text, control.valueText)
      assert.equal(observed.role, "ControlType.ProgressBar")
      assert.equal(observed.textReadOnly, true)
      sample.push({phase, ...observed})
    }
    return sample
  } finally {
    await hosted.close()
  }
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({executablePath, headless: true})
  const profiles = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const page = await browser.newPage({viewport: {width: 840, height: 600}})
      try {
        await page.goto(`http://127.0.0.1:4260/progress-parts.html?style=${style}&mode=${mode}`, {waitUntil: "networkidle"})
        await page.waitForFunction(() => document.querySelector("[data-testid=basic]")?.getAttribute("aria-labelledby"))
        const cdp = await page.context().newCDPSession(page)
        const readings = []
        for (const [index, phase] of phases.entries()) {
          if (index) await page.locator("#advance").click()
          await page.waitForFunction(phase => document.querySelector("main").dataset.phase === phase, phase)
          const controls = []
          for (const id of Object.keys(labels)) controls.push(await reading(page, cdp, id))
          for (const control of controls) {
            const value = control.id === "inner" ? 25 : [40, 80, null, 0][index]
            const text = control.id === "inner" ? "25%" : ["40%", "80%", "indeterminate progress", "-0%"][index]
            assert.equal(control.value, value)
            assert.equal(control.valueText, text)
            assert.deepEqual([control.min, control.max], [0, 100])
          }
          readings.push({phase, controls})
        }
        profiles.push({style, mode, readings})
      } finally {
        await page.close()
      }
    }
  }
  const inputs = ["upstream/base/progress.tsx", "reference/progress-parts.tsx", "reference/progress-parts.html",
    "reference/capture-progress-accessibility.mjs", "reference/generated/nova/progress.tsx", "reference/generated/vega/progress.tsx",
    "reference/node_modules/@base-ui/react/progress/root/ProgressRoot.mjs",
    "reference/node_modules/@base-ui/react/progress/label/ProgressLabel.mjs"]
  if (includeUia) inputs.push("tools/capture_progress_uia.ps1")
  const sources = Object.fromEntries(await Promise.all(inputs.map(async input => {
    const bytes = await fs.readFile(path.join(root, "..", input))
    return [input, createHash("sha256").update(bytes).digest("hex")]
  })))
  await fs.mkdir(output, {recursive: true})
  const windowsUiAutomation = includeUia ? await windowsSample(profiles[0]) : undefined
  await fs.writeFile(path.join(output, "browser-progress-accessibility.json"),
    JSON.stringify({browser: browser.version(), sources, profiles, windowsUiAutomation}, null, 2) + "\n")
  console.log(`${profiles.length} Chromium accessibility profiles`)
} finally {
  await browser?.close()
  await server.close()
}
