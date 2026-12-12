import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["popup-action-attributes.html"], include: ["@base-ui/react", "@base-ui/react/drawer", "@base-ui/react/menu"] },
  server: { host: "127.0.0.1", port: 4361, strictPort: true, watch: null, ws: false }
})
const kinds = ["dialog", "sheet", "alert", "drawer", "popover", "menu"]
const profiles = []
const reports = {}
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe"
  })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ reducedMotion: "reduce" })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    for (const kind of kinds) {
      const url = new URL("http://127.0.0.1:4361/popup-action-attributes.html")
      url.search = new URLSearchParams({ kind, style, mode })
      await page.goto(url.toString(), { waitUntil: "networkidle" })
      const first = page.getByTestId("first")
      const second = page.getByTestId("second")
      const marker = page.getByRole(kind === "menu" ? "menuitem" : "heading", { name: "Confirm" })
      const read = () => page.locator("button").evaluateAll(nodes => Object.fromEntries(nodes.map(node => [
        node.dataset.testid ?? "builtin",
        Object.fromEntries(["slot", "popup-open", "disabled", "pressed"].flatMap(key =>
          node.hasAttribute("data-" + key) ? [[key, node.getAttribute("data-" + key)]] : []))
      ])))
      const closed = await read()
      await second.click()
      await marker.waitFor()
      const opened = await read()
      assert.equal(opened.second["popup-open"], "")
      assert.equal(opened.second.pressed, kind === "popover" || kind === "menu" ? "" : undefined)
      assert.deepEqual(opened.first, closed.first)
      assert.equal(opened.custom.slot, "app-trigger")
      assert.equal(opened.removed.slot, undefined)
      assert.equal(opened.disabled.disabled, "")
      if (kind === "popover" || kind === "menu") await page.keyboard.press("Escape")
      else await page.getByTestId("close").click()
      await marker.waitFor({ state: "hidden" })
      assert.deepEqual(await read(), closed)
      await first.press("Enter")
      await marker.waitFor()
      const reopened = await read()
      assert.deepEqual(reopened.first, opened.second)
      assert.deepEqual(reopened.second, closed.second)
      const report = { closed, opened }
      if (kind === "popover") {
        await page.keyboard.press("Escape")
        await marker.waitFor({ state: "hidden" })
        await page.getByTestId("hover").hover()
        await marker.waitFor()
        report.hover = (await read()).hover
        assert.deepEqual(report.hover, { slot: "popover-trigger", "popup-open": "" })
      }
      reports[kind] ??= report
      assert.deepEqual(report, reports[kind])
    }
    assert.deepEqual(errors, [])
    profiles.push(style + "/" + mode)
    console.log(style, mode, kinds.length, "popup families")
    await page.close()
  }
  const files = [
    ...["button", "dialog", "alert-dialog", "sheet", "drawer", "popover", "dropdown-menu"].map(name => "upstream/base/" + name + ".tsx"),
    "reference/popup-action-attributes.html", "reference/popup-action-attributes.tsx",
    "reference/capture-popup-action-attributes.mjs", "reference/document-theme.ts",
    ...["dialog/trigger/DialogTrigger", "dialog/close/DialogClose", "popover/trigger/PopoverTrigger",
      "drawer/trigger/DrawerTrigger", "drawer/close/DrawerClose", "menu/trigger/MenuTrigger", "utils/popupStateMapping",
      "internals/useRenderElement", "merge-props/mergeProps"].map(name => "reference/node_modules/@base-ui/react/" + name + ".mjs")
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async name =>
    [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/popup-action-attributes-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, profiles, reports }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
