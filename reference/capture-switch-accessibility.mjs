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
const ids = ["direct", "sibling", "wrapped", "implicit", "read-only", "disabled"]
const names = {
  direct: "Notifications", sibling: "Sync controls", wrapped: "Data archive",
  implicit: "Local storage Hidden input fallback", "read-only": "Send receipts", disabled: "Delivery tracking",
}
const phases = ["initial", "toggled", "updated", "blocked"]
const updatedNames = { sibling: "Auto sync", wrapped: "Saved archive" }
const expectedActions = {
  direct: "accepted", sibling: "accepted", wrapped: "accepted", implicit: "accepted",
  "read-only": "accepted", disabled: "disabled", updated: "disabled",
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
        identity: ax.nodeId,
      }
    }
    snapshots[phase] = nodes
  }
  assert.deepEqual(ids.map(id => snapshots.initial[id].checked), [false, false, false, false, true, true])
  for (const phase of phases.slice(1)) assert.ok(ids.every(id => snapshots[phase][id].checked))
  assert.ok(snapshots.initial.direct.enabled && !snapshots.updated.direct.enabled)
  return snapshots
}

let browser
try {
  await server.listen()
  await fs.mkdir(output, { recursive: true })
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe" })
  const page = await browser.newPage()
  const snapshots = await browserStates(page)
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(repo, "upstream/manifest.json"), "utf8"))
  const report = { upstream, chromium: browser.version(), browserSources: await hashes(sources), browser: snapshots }
  await fs.writeFile(path.join(output, "browser.json"), JSON.stringify(report, null, 2) + "\n")
  if (exe) {
    const { [exe]: nativeExecutable } = await hashes([exe])
    const { stdout } = await run("pwsh.exe", ["-NoProfile", "-NonInteractive", "-File",
      path.join(repo, "tools/capture_switch_uia.ps1"), "-Executable", exe],
      { timeout: 40000, windowsHide: true, maxBuffer: 1024 * 1024 })
    const native = JSON.parse(stdout)
    assert.equal((await hashes([exe]))[exe], nativeExecutable)
    const nativeSources = await hashes(["Cargo.lock", "src/switch.rs", "src/checkable.rs",
      "src/label/link.rs", "examples/switch_accessibility.rs", "tools/capture_switch_uia.ps1",
      "tools/windows_uia_properties.cs"])
    const mismatches = []
    const knownDifferences = []
    for (const phase of phases) for (const id of ids) {
      const observed = native.phases[phase][id]
      const expected = snapshots[phase][id]
      for (const prop of ["name", "checked", "enabled", "focusable"]) {
        if (observed[prop] === expected[prop]) continue
        const diff = { phase, id, property: prop, native: observed[prop], browser: expected[prop] }
        // Browser reference-name traversal includes the explicit name of a nonnative
        // Switch inside its own Label. The native Label currently exports its own text.
        if (id === "implicit" && prop === "name" && observed.name === "Local storage"
          && expected.name === "Local storage Hidden input fallback") {
          knownDifferences.push(diff)
        } else {
          mismatches.push(diff)
        }
      }
      assert.equal(observed.role, "ControlType.Button", phase + "/" + id)
      assert.equal(observed.ariaRole, expected.role, phase + "/" + id)
      assert.ok(observed.identity, phase + "/" + id)
      assert.equal(observed.identity, native.phases.initial[id].identity, phase + "/" + id)
    }
    assert.deepEqual(native.actions, expectedActions)
    await fs.writeFile(path.join(output, "comparison.json"), JSON.stringify({
      ...report, native, nativeExecutable, nativeSources, mismatches, knownDifferences,
    }, null, 2) + "\n")
    assert.deepEqual(mismatches, [])
    console.log(`${phases.length * ids.length} Windows UIA and Chromium AX state pairs checked, ${knownDifferences.length} explicit name differences`)
  } else {
    console.log(`${phases.length * ids.length} Chromium AX states captured`)
  }
} finally {
  await browser?.close()
  await server.close()
}
