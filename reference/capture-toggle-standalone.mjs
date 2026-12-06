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
const repo = path.resolve(root, "..")
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/toggle-standalone-acceptance"))
const executable = process.argv[3] && path.resolve(process.argv[3])
const port = 4494
const ids = ["controlled", "uncontrolled", "custom", "veto", "disabled"]
const names = ["Controlled bold", "Italic", "Custom underline", "Veto", "Disabled"]
const run = promisify(execFile)
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["toggle-standalone.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})

async function hashes(files) {
  return Object.fromEntries(await Promise.all(files.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.resolve(repo, file))).digest("hex")])))
}

async function captureBrowser(page, style, mode) {
  await page.goto("http://127.0.0.1:" + port + "/toggle-standalone.html?" + new URLSearchParams({ style, mode }))
  await page.getByTestId("controlled").waitFor()
  await page.evaluate(() => document.fonts.ready)
  const cdp = await page.context().newCDPSession(page)
  await cdp.send("Accessibility.enable")
  const { root: document } = await cdp.send("DOM.getDocument")
  const identity = {}
  const phases = {}
  const snapshot = async (phase, trace, pressed, disabled = false) => {
    const nodes = {}
    for (const [index, id] of ids.entries()) {
      const attrs = page.getByTestId(id)
      const { nodeId } = await cdp.send("DOM.querySelector", {
        nodeId: document.nodeId, selector: '[data-testid="' + id + '"]',
      })
      assert.ok(nodeId, id)
      const { nodes: [ax] } = await cdp.send("Accessibility.getPartialAXTree", { nodeId, fetchRelatives: false })
      const props = Object.fromEntries(ax.properties.map(prop => [prop.name, prop.value.value]))
      assert.equal(ax.ignored, false, id)
      assert.equal(ax.name.value, names[index], phase + "/" + id)
      assert.equal(await attrs.getAttribute("aria-pressed"), String(pressed.includes(id)), phase + "/" + id)
      assert.equal(props.pressed === "true", pressed.includes(id), "AX " + phase + "/" + id)
      assert.equal(!!props.disabled, id === "disabled" || disabled && ["controlled", "custom"].includes(id), id)
      identity[id] ??= ax.nodeId
      assert.equal(ax.nodeId, identity[id], phase + "/" + id)
      nodes[id] = {
        name: ax.name.value, role: ax.role.value, enabled: !props.disabled,
        focusable: props.focusable === true, pressed: props.pressed === "true", identity: ax.nodeId,
      }
    }
    assert.equal(await page.getByTestId("trace").textContent(), trace, phase)
    phases[phase] = { nodes, trace }
  }

  await snapshot("initial", "Ready", ["disabled"])
  await page.screenshot({ path: path.join(output, "browser-toggle-standalone-" + style + "-" + mode + ".png") })
  await page.getByTestId("controlled").click()
  await snapshot("request-on", "controlled:1", ["disabled"])
  await page.getByTestId("controlled").press("Space")
  await snapshot("request-on-again", "controlled:1 controlled:1", ["disabled"])
  await page.getByTestId("uncontrolled").click()
  const prefix = "controlled:1 controlled:1 uncontrolled:1"
  await snapshot("uncontrolled-on", prefix, ["uncontrolled", "disabled"])
  await page.getByText("Custom underline", { exact: true }).click()
  const custom = prefix + " custom:1"
  await snapshot("custom-on", custom, ["uncontrolled", "custom", "disabled"])
  await page.getByTestId("veto").press("Enter")
  const veto = custom + " veto:1"
  await snapshot("veto", veto, ["uncontrolled", "custom", "disabled"])
  await page.getByTestId("publish").click()
  const current = ["controlled", "uncontrolled", "custom", "disabled"]
  await snapshot("published", veto, current)
  await page.getByTestId("controlled").press("Enter")
  const proposedOff = veto + " controlled:0"
  await snapshot("request-off", proposedOff, current)
  await page.getByTestId("disable").click()
  await snapshot("disabled", proposedOff, current, true)
  for (const id of ["controlled", "custom", "disabled"]) {
    await page.getByTestId(id).evaluate(node => node.click())
  }
  await snapshot("blocked", proposedOff, current, true)
  return phases
}

let browser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe" })
  const upstream = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8")).commit
  const report = {
    upstream, chromium: browser.version(),
    browserSources: await hashes([
      "upstream/base/toggle.tsx", "reference/package-lock.json", "reference/toggle-standalone.html",
      "reference/toggle-standalone.tsx", "reference/capture-toggle-standalone.mjs",
    ]),
    profiles: [], mismatches: [],
  }
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 350, height: 370 }, deviceScaleFactor: 1 })
    const expected = await captureBrowser(page, style, mode)
    await page.close()
    const profile = { style, mode, browser: expected }
    if (executable) {
      const { stdout, stderr } = await run("pwsh.exe", ["-NoProfile", "-NonInteractive", "-File",
        path.join(repo, "tools/capture_toggle_uia.ps1"), "-Executable", executable], {
        timeout: 35000, windowsHide: true, env: { ...process.env, SHADCN_MODE: mode, SHADCN_STYLE: style },
      })
      await fs.writeFile(path.join(output, "native-" + style + "-" + mode + ".log"), stderr)
      profile.native = JSON.parse(stdout)
      const difference = (phase, id, name, native, browser) => {
        if (native !== browser) report.mismatches.push({ style, mode, phase, id, property: name, native, browser })
      }
      for (const [phase, expectedPhase] of Object.entries(expected)) {
        const native = profile.native.phases[phase]
        difference(phase, "trace", "proposals", native.trace, expectedPhase.trace)
        for (const id of ids) {
          const node = native.nodes[id]
          const expectedNode = expectedPhase.nodes[id]
          for (const prop of ["name", "enabled", "focusable", "pressed"]) {
            difference(phase, id, prop, node[prop], expectedNode[prop])
          }
          // Chromium exposes Button with a pressed state. UIA uses Button plus TogglePattern.
          assert.equal(expectedNode.role, "button")
          difference(phase, id, "uiaButton", node.role, "ControlType.Button")
          difference(phase, id, "stableIdentity", node.identity, profile.native.phases.initial.nodes[id].identity)
        }
      }
      for (const [action, actual] of Object.entries(profile.native.actions)) {
        difference(action, "uia", "acceptance", actual, action.startsWith("blocked-") ? "disabled" : "accepted")
      }
    }
    report.profiles.push(profile)
  }
  if (executable) {
    report.nativeSources = await hashes([
      executable, "Cargo.lock", "src/toggle.rs", "src/toggle/state.rs",
      "examples/toggle_standalone.rs", "tools/capture_toggle_uia.ps1",
    ])
    report.nativeExecutable = report.nativeSources[executable]
    delete report.nativeSources[executable]
  }
  await fs.writeFile(path.join(output, "summary.json"), JSON.stringify(report, null, 2) + "\n")
  assert.equal(report.mismatches.length, 0, JSON.stringify(report.mismatches.slice(0, 4), null, 2))
  console.log(executable
    ? "40 standalone Toggle phases and 200 platform nodes agree with Chromium"
    : "Captured 40 pinned Chromium standalone Toggle phases")
} finally {
  await browser?.close()
  await server.close()
}
