import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const artifacts = path.join(repo, "artifacts")
await fs.mkdir(artifacts, { recursive: true })
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  server: { host: "127.0.0.1", port: 4288, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 450, height: 220 }, deviceScaleFactor: 1 })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    await page.goto("http://127.0.0.1:4288/toggle-group-values.html?" + new URLSearchParams({ style, mode }))
    const group = page.getByRole("group")
    await group.waitFor()
    await page.evaluate(() => {
      window.toggleValueNodeIds = new WeakMap()
      window.toggleValueNodeCount = 0
    })
    const phases = []
    const selection = page.getByTestId("selection")
    const names = new Map()
    const initial = ["implicit", "empty-a", "empty-b", "named"]
    const reversed = initial.toReversed()
    const replaced = reversed.map(id => id === "empty-b" ? "replacement" : id)
    const originalNodes = new Map()
    const read = async (action, order, selected, newValue) => {
      if (action) await page.getByTestId(action).click()
      const values = JSON.parse(await selection.getAttribute("data-values"))
      if (newValue) {
        const value = values.at(-1)
        assert.equal(typeof value, "string", action)
        assert.ok(value.length > 0 && !names.has(value), action)
        if (newValue === "named") assert.equal(value, "fixed", action)
        names.set(value, newValue)
      }
      assert.deepEqual(values.map(value => names.get(value)), selected, action)
      const items = await group.getByRole("button").evaluateAll(buttons => buttons.map(button => {
        if (!window.toggleValueNodeIds.has(button)) {
          window.toggleValueNodeIds.set(button, window.toggleValueNodeCount++)
        }
        return {
          id: button.dataset.testid, pressed: button.getAttribute("aria-pressed") === "true",
          identity: window.toggleValueNodeIds.get(button),
        }
      }))
      assert.deepEqual(items.map(item => item.id), order, action)
      for (const { id, pressed, identity } of items) {
        assert.equal(pressed, selected.includes(id), id)
        if (originalNodes.has(id)) assert.equal(identity, originalNodes.get(id), action)
        else {
          assert.ok(![...originalNodes.values()].includes(identity), action)
          originalNodes.set(id, identity)
        }
      }
      phases.push({ action, values, selection: selected, items })
    }
    await read(null, initial, [])
    await read("implicit", initial, ["implicit"], "implicit")
    await read("empty-a", initial, ["implicit", "empty-a"], "empty-a")
    await read("empty-b", initial, ["implicit", "empty-a", "empty-b"], "empty-b")
    await read("named", initial, initial, "named")
    await read("reorder", reversed, initial)
    await read("empty-a", reversed, ["implicit", "empty-b", "named"])
    await read("replace", replaced, ["implicit", "empty-b", "named"])
    await read("replacement", replaced, ["implicit", "empty-b", "named", "replacement"], "replacement")
    await page.evaluate(() => document.fonts.ready)
    await page.mouse.move(420, 190)
    await page.screenshot({
      path: path.join(artifacts, ["browser-toggle-group-values", style, mode].join("-") + ".png"),
      animations: "disabled",
    })
    const reorderedReplacement = replaced.toReversed()
    await read("reorder", reorderedReplacement, ["implicit", "empty-b", "named", "replacement"])
    await read("single", reorderedReplacement, ["implicit", "empty-b", "named", "replacement"])
    await read("empty-a", reorderedReplacement, ["empty-a"])
    await read("empty-a", reorderedReplacement, [])
    assert.deepEqual(errors, [])
    reports.push({ style, mode, phases })
    await page.close()
  }
  const paths = [
    "upstream/base/toggle.tsx", "upstream/base/toggle-group.tsx", "upstream/base/button.tsx",
    "upstream/styles/nova.css", "upstream/styles/vega.css", "reference/package-lock.json",
    "reference/generate.mjs", "reference/toggle-group-values.html", "reference/toggle-group-values.tsx",
    "reference/capture-toggle-group-values.mjs",
    "reference/node_modules/@base-ui/react/toggle/Toggle.mjs",
    "reference/node_modules/@base-ui/react/toggle-group/ToggleGroup.mjs",
    "reference/node_modules/@base-ui/react/internals/useBaseUiId.mjs",
    "reference/node_modules/@base-ui/utils/useId.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(paths.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/toggle-group-values-browser.json"), JSON.stringify({
    browser: await browser.version(), sources, reports,
  }, null, 2) + "\n")
  console.log(reports.length + " ToggleGroup value scenes / " + reports.reduce((n, report) => n + report.phases.length, 0) + " states")
} finally {
  await browser?.close()
  await server.close()
}
