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
const output = path.resolve(process.argv[2] ?? path.join(repo, "artifacts/switch-accessibility"))
const exe = process.argv[3] && path.resolve(process.argv[3])
const port = 4394
const ids = ["direct", "sibling", "wrapped", "implicit", "named", "adjacent", "ordered", "read-only", "disabled"]
const names = {
  direct: "Notifications", sibling: "Sync controls", wrapped: "Data archive",
  implicit: "Local storage Hidden input fallback privacy",
  named: "Notification policy", adjacent: "Adjacent label", ordered: "First ordered label",
  "read-only": "Send receipts", disabled: "Delivery tracking",
}
const phases = ["initial", "toggled", "updated", "blocked"]
const updatedNames = { sibling: "Auto sync Backup sync", wrapped: "Saved archive", implicit: "Local storage Device backup privacy" }
const expectedActions = {
  direct: "accepted", sibling: "accepted", wrapped: "accepted", implicit: "accepted",
  named: "accepted", adjacent: "accepted", ordered: "accepted", "read-only": "accepted", disabled: "disabled", updated: "disabled",
}
const sources = [
  "upstream/manifest.json", "upstream/base/switch.tsx", "upstream/base/label.tsx",
  "reference/switch-accessibility.html", "reference/switch-accessibility.tsx",
  "reference/capture-switch-accessibility.mjs", "reference/generate.mjs",
  "reference/document-theme.ts", "reference/package-lock.json",
]
const run = promisify(execFile)
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, "vite"),
  optimizeDeps: { entries: ["switch-accessibility.html"] },
  server: { host: "127.0.0.1", port, strictPort: true },
})

async function hashes(files) {
  return Object.fromEntries(await Promise.all(files.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.resolve(repo, file))).digest("hex")])))
}

async function browserStates(page) {
  await page.goto(`http://127.0.0.1:${port}/switch-accessibility.html`)
  await page.getByRole("switch", { name: "Local storage" }).waitFor()
  const cdp = await page.context().newCDPSession(page)
  await cdp.send("Accessibility.enable")
  const { root: document } = await cdp.send("DOM.getDocument")
  const selector = id => '[data-fixture="' + id + '"]'
  const identity = {}
  const snapshots = {}
  for (const phase of phases) {
    if (phase === "toggled") {
      for (const id of ids.slice(0, -1)) await page.locator(selector(id)).press("Space")
      await page.locator(selector("disabled")).focus()
      await page.keyboard.press("Space")
    }
    if (phase === "updated") {
      await page.locator("#update").click()
      await page.getByRole("switch", { name: "Saved archive" }).waitFor()
    }
    if (phase === "blocked") {
      await page.locator(selector("direct")).focus()
      await page.keyboard.press("Space")
    }
    const nodes = {}
    for (const id of ids) {
      const { nodeId } = await cdp.send("DOM.querySelector", { nodeId: document.nodeId, selector: selector(id) })
      assert.ok(nodeId, id)
      const { nodes: [ax] } = await cdp.send("Accessibility.getPartialAXTree", { nodeId, fetchRelatives: false })
      assert.equal(ax.ignored, false, JSON.stringify({phase, id, nodeId, ax}))
      assert.equal(ax.role.value, "switch", id)
      const props = Object.fromEntries(ax.properties.map(prop => [prop.name, prop.value.value]))
      assert.ok(["true", "false"].includes(props.checked), id + "/" + props.checked)
      const updated = phase === "updated" || phase === "blocked"
      const name = (updated && updatedNames[id]) || names[id]
      assert.equal(ax.name.value, name, phase + "/" + id)
      identity[id] ??= ax.nodeId
      assert.equal(ax.nodeId, identity[id], phase + "/" + id)
      nodes[id] = {
        name: ax.name.value, role: ax.role.value, enabled: !props.disabled,
        checked: props.checked === "true", focusable: props.focusable === true,
        required: await page.locator(selector(id)).getAttribute("aria-required") === "true",
        readOnly: await page.locator(selector(id)).getAttribute("aria-readonly") === "true",
        axRequired: props.required ?? null, identity: ax.nodeId,
      }
    }
    snapshots[phase] = nodes
  }
  for (const id of ids) assert.equal(snapshots.initial[id].checked, ["read-only", "disabled"].includes(id), id)
  for (const phase of phases.slice(1)) assert.ok(ids.every(id => snapshots[phase][id].checked))
  assert.ok(snapshots.initial.direct.enabled && !snapshots.updated.direct.enabled)
  assert.equal(snapshots.initial.sibling.required, false)
  assert.equal(snapshots.updated.sibling.required, true)
  assert.ok(phases.every(phase => snapshots[phase]["read-only"].required))
  const labelActivation = []
  for (const [id, checked] of [["earlier-adjacent-label", false], ["adjacent-label", true]]) {
    await page.locator("#" + id).click()
    const toggle = page.getByRole("switch", { name: names.adjacent, exact: true })
    const observed = await toggle.getAttribute("aria-checked")
    assert.equal(observed, String(checked), id)
    labelActivation.push({ id, checked, name: names.adjacent })
  }
  const labelVisibility = []
  for (const visible of [false, true]) {
    await page.locator("#toggle-label-display").click()
    const expected = visible ? names.adjacent : names.adjacent + " Extra detail"
    const toggle = page.getByRole("switch", { name: expected, exact: true })
    await toggle.waitFor({ timeout: 5000 })
    assert.equal(await page.locator("#adjacent-label").isVisible(), visible)
    assert.equal(await toggle.getAttribute("aria-checked"), "true")
    const hostName = visible ? updatedNames.sibling : "Auto sync"
    assert.equal(await page.getByText("Backup sync", { exact: true }).isVisible(), visible)
    const { nodeId } = await cdp.send("DOM.querySelector", { nodeId: document.nodeId, selector: selector("sibling") })
    const { nodes: [host] } = await cdp.send("Accessibility.getPartialAXTree", { nodeId, fetchRelatives: false })
    assert.equal(host.name.value, hostName, "actual Chromium name of the native button")
    labelVisibility.push({ visible, name: expected, checked: true, hostName })
  }
  const explicitLabelReferences = []
  const cycle = page.locator("#cycle-label-reference")
  for (const [phase, name] of [
    ["explicit", "Second ordered label First ordered label"],
    ["missing", "Ignored ordered name"],
    ["empty", "Ignored ordered name"],
    ["automatic", names.ordered],
  ]) {
    await cycle.click()
    assert.equal(await cycle.getAttribute("aria-label"), phase)
    const { nodeId } = await cdp.send("DOM.querySelector", { nodeId: document.nodeId, selector: selector("ordered") })
    const { nodes: [ax] } = await cdp.send("Accessibility.getPartialAXTree", { nodeId, fetchRelatives: false })
    assert.equal(ax.name.value, name, phase)
    assert.equal(ax.nodeId, identity.ordered, phase)
    const checked = ax.properties.some(prop => prop.name === "checked" && prop.value.value === "true")
    assert.equal(checked, true, phase)
    explicitLabelReferences.push({ phase, name: ax.name.value, checked })
  }
  return { snapshots, labelActivation, labelVisibility, explicitLabelReferences }
}

let browser
try {
  await server.listen()
  await fs.mkdir(output, { recursive: true })
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe" })
  const page = await browser.newPage()
  const { snapshots, labelActivation, labelVisibility, explicitLabelReferences } = await browserStates(page)
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const report = { upstream, chromium: browser.version(), browserSources: await hashes(sources), browser: snapshots, labelActivation, labelVisibility, explicitLabelReferences }
  await fs.writeFile(path.join(output, "browser.json"), JSON.stringify(report, null, 2) + "\n")
  if (exe) {
    const { [exe]: nativeExecutable } = await hashes([exe])
    const { stdout } = await run("pwsh.exe", ["-NoProfile", "-NonInteractive", "-File",
      path.join(repo, "tools/capture_switch_uia.ps1"), "-Executable", exe],
      { timeout: 40000, windowsHide: true, maxBuffer: 1024 * 1024 })
    const native = JSON.parse(stdout)
    assert.equal((await hashes([exe]))[exe], nativeExecutable)
    const nativeSources = await hashes(["Cargo.lock", "src/switch.rs", "src/checkable.rs",
      "src/data.rs", "src/field/label.rs", "src/label.rs", "src/label/link.rs",
      "src/label/link/model.rs", "src/label/link/relations.rs", "examples/switch_accessibility.rs",
      "tools/capture_switch_uia.ps1", "tools/windows_uia_properties.cs"])
    const mismatches = [], readOnlyProjection = []

    for (const phase of phases) for (const id of ids) {
      const observed = native.phases[phase][id]
      const expected = snapshots[phase][id]
      // Chromium AX omits required for this role. Verify the native UIA property against the
      // installed Switch's declaration and record the browser AX result separately.
      for (const prop of ["name", "checked", "enabled", "focusable", "required"]) {
        if (observed[prop] === expected[prop]) continue
        mismatches.push({ phase, id, property: prop, native: observed[prop], browser: expected[prop] })
      }
      if (expected.readOnly) {
        const uiAutomation = observed.ariaProperties.split(";").includes("readonly=true")
        readOnlyProjection.push({phase, id, chromium: expected.readOnly, uiAutomation})
      }
      assert.equal(observed.role, "ControlType.Button", phase + "/" + id)
      assert.equal(observed.ariaRole, expected.role, phase + "/" + id)
      assert.ok(observed.identity, phase + "/" + id)
      assert.equal(observed.identity, native.phases.initial[id].identity, phase + "/" + id)
    }
    assert.deepEqual(native.actions, expectedActions)
    assert.deepEqual(native.labelActivation, labelActivation)
    await fs.writeFile(path.join(output, "comparison.json"), JSON.stringify({
      ...report, native, nativeExecutable, nativeSources, mismatches, readOnlyProjection,
    }, null, 2) + "\n")
    assert.deepEqual(mismatches, [])
    assert.deepEqual(native.labelVisibility, labelVisibility)
    assert.deepEqual(native.explicitLabelReferences, explicitLabelReferences)
    console.log(`${phases.length * ids.length} Windows UIA and Chromium AX state pairs match`)
    if (readOnlyProjection.some(state => !state.uiAutomation)) {
      console.log("Open platform difference: Windows UIA AriaProperties omits readonly=true")
    }
  } else {
    console.log(`${phases.length * ids.length} Chromium AX states captured`)
  }
} finally {
  await browser?.close()
  await server.close()
}
