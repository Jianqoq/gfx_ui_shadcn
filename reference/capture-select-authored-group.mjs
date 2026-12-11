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
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["select-authored-group.html"] },
  server: { host: "127.0.0.1", port: 4339, strictPort: true, watch: null, ws: false },
})
const phases = [
  ["initial"],
  ["renamed", "rename"],
  ["secondary-added", "add-secondary"],
  ["inactive-renamed", "rename-inactive"],
  ["inactive-removed", "remove-primary"],
  ["primary-reattached", "attach-primary"],
  ["active-removed", "remove-primary"],
  ["primary-restored", "attach-primary"],
  ["primary-replaced", "replace"],
]
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 520, height: 410 } })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const url = new URL("http://127.0.0.1:4339/select-authored-group.html")
    url.searchParams.set("style", style)
    url.searchParams.set("mode", mode)
    await page.goto(url.toString())
    await page.addStyleTag({ content: "* { transition-duration: 0s !important; animation-duration: 0s !important; }" })
    await page.getByTestId("outer").waitFor()
    await page.evaluate(() => document.fonts.ready)
    async function group(id) {
      const node = page.getByTestId(id)
      const firstLine = (await node.ariaSnapshot()).split("\n")[0]
      const parsedName = /^- group(?: ("[^"]*"))?/.exec(firstLine)
      assert.ok(parsedName, firstLine)
      const data = await node.evaluate(element => {
        const id = element.getAttribute("aria-labelledby")
        const target = id === null ? null : document.getElementById(id)
        return { label: target?.dataset.testid ?? null, tag: element.tagName, slot: element.dataset.slot, author: element.dataset.author }
      })
      return { ...data, name: parsedName[1] ? JSON.parse(parsedName[1]) : null }
    }
    const states = {}
    for (const [state, command] of phases) {
      if (command) await page.evaluate(command => window.dispatchEvent(new CustomEvent("select-group-command", {detail: command})), command)
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
      assert.deepEqual(errors, [], [style, mode, state].join("/"))
      states[state] = {
        outer: await group("outer"),
        inner: await group("inner"),
        primary: await page.getByTestId("outer").evaluate(outer => {
          const label = outer.querySelector('[data-testid="primary"]')
          if (!label) return null
          const group = outer.getBoundingClientRect()
          const bounds = label.getBoundingClientRect()
          const glyph = label.querySelector('[data-testid="mark"]').getBoundingClientRect()
          return {
            labelX: bounds.x - group.x, labelY: bounds.y - group.y, height: bounds.height,
            glyphX: glyph.x - bounds.x, glyphY: glyph.y - bounds.y, glyphWidth: glyph.width,
            slot: label.dataset.slot, tag: label.tagName, author: label.dataset.author,
          }
        }),
      }
    }
    assert.equal(states.initial.outer.name, "US markets")
    assert.equal(states["secondary-added"].outer.label, "secondary")
    assert.equal(states["primary-reattached"].outer.label, "primary")
    assert.equal(states["active-removed"].outer.label, null)
    assert.equal(states["active-removed"].outer.name, null)
    assert.equal(states["primary-replaced"].outer.name, "Global markets")
    reports.push({ style, mode, states })
    await page.close()
  }
  const files = [
    "upstream/base/select.tsx",
    "reference/node_modules/@base-ui/react/select/group/SelectGroup.mjs",
    "reference/node_modules/@base-ui/react/select/group-label/SelectGroupLabel.mjs",
    "reference/select-authored-group.html", "reference/select-authored-group.tsx", "reference/capture-select-authored-group.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-authored-group-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(reports.length, "official authored Select Group profiles captured")
} finally {
  await browser?.close()
  await server.close()
}
