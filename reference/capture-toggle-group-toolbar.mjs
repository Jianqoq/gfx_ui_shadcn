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

const scenarios = {
  horizontal: [
    ["entry", "start", "focus:before", "key:Tab"],
    ["enter-group", "bold", "key:ArrowRight"],
    ["vertical-key-ignored", "bold", "key:ArrowDown"],
    ["press-bold", "bold", "key:Space"],
    ["skip-disabled-toggle", "underline", "key:ArrowRight"],
    ["exit-group", "soft", "key:ArrowRight"],
    ["disabled-enter", "soft", "key:Enter"],
    ["disabled-space", "soft", "key:Space"],
    ["home-ignored", "soft", "key:Home"],
    ["last", "end", "key:ArrowRight"],
    ["press-end", "end", "down:Space"],
    ["repeat-end", "end", "down:Space"],
    ["release-end", "end", "up:Space"],
    ["wrap", "start", "key:ArrowRight"],
    ["tab-exits", "after", "key:Tab"],
    ["reverse-enters", "start", "key:Shift+Tab"],
    ["group-disabled", "start", "script:group-state"],
    ["skip-disabled-group", "soft", "key:ArrowRight"],
    ["toolbar-disabled", "soft", "script:toolbar-state"],
    ["disabled-toolbar-buttons-remain-focusable", "end", "key:ArrowRight"],
    ["toolbar-disabled-exits", "after", "key:Tab"],
    ["reenable", "after", "script:toolbar-state", "script:group-state"],
    ["retained-entry", "end", "key:Shift+Tab"],
  ],
  vertical: [
    ["entry", "start", "focus:before", "key:Tab"],
    ["horizontal-key-ignored", "start", "key:ArrowRight"],
    ["enter-group", "bold", "key:ArrowDown"],
    ["skip-disabled-toggle", "underline", "key:ArrowDown"],
    ["exit-group", "soft", "key:ArrowDown"],
    ["last", "end", "key:ArrowDown"],
    ["no-wrap", "end", "key:ArrowDown"],
    ["up", "soft", "key:ArrowUp"],
    ["tab-exits", "after", "key:Tab"],
    ["retained-entry", "soft", "key:Shift+Tab"],
  ],
  rtl: [
    ["entry", "start", "focus:before", "key:Tab"],
    ["rtl-enter-group", "bold", "key:ArrowLeft"],
    ["rtl-skip-disabled", "underline", "key:ArrowLeft"],
    ["modified-key-ignored", "underline", "key:Control+ArrowLeft"],
    ["rtl-reverse", "bold", "key:ArrowRight"],
    ["rtl-previous", "start", "key:ArrowRight"],
    ["rtl-wrap", "end", "key:ArrowRight"],
    ["tab-exits", "after", "key:Tab"],
  ],
}

const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["toggle-group-toolbar.html"], include: ["@base-ui/react/toolbar"] },
  server: { host: "127.0.0.1", port: 4298, strictPort: true },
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
    for (const [scenario, steps] of Object.entries(scenarios)) {
      const page = await browser.newPage({ viewport: { width: 680, height: 330 }, deviceScaleFactor: 1 })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      await page.goto("http://127.0.0.1:4298/toggle-group-toolbar.html?" + new URLSearchParams({ style, mode, scenario }))
      const id = name => page.getByTestId(name)
      await id("before").waitFor()
      await page.addStyleTag({ content: "*, *::before, *::after { transition-duration: 0s !important; }" })
      await page.evaluate(() => document.fonts.ready)
      const phases = []
      for (const [phase, expected, ...actions] of steps) {
        for (const action of actions) {
          const [method, arg] = action.split(":")
          if (method === "key") await page.keyboard.press(arg)
          if (method === "down") await page.keyboard.down(arg)
          if (method === "up") await page.keyboard.up(arg)
          if (method === "focus") await id(arg).focus()
          if (method === "script") await id(arg).evaluate(el => el.click())
        }
        await page.evaluate(() => new Promise(requestAnimationFrame))
        const state = await page.evaluate(() => {
          const id = name => document.querySelector(`[data-testid="${name}"]`)
          const toolbar = id("toolbar")
          const box = node => {
            const { x, y, width, height } = node.getBoundingClientRect()
            return [x, y, width, height]
          }
          return {
            focus: document.activeElement?.getAttribute("data-testid"),
            orientation: toolbar.getAttribute("aria-orientation"),
            role: toolbar.getAttribute("role"), name: toolbar.getAttribute("aria-label"),
            groupRoles: ["section", "toggles"].map(name => id(name).getAttribute("role")),
            selected: JSON.parse(id("state").dataset.selected),
            activations: Number(id("state").dataset.count),
            items: [...toolbar.querySelectorAll("button")].map(node => ({
              id: node.dataset.testid,
              disabled: node.disabled || node.getAttribute("aria-disabled") === "true",
              focusable: !node.disabled,
              tab: node.tabIndex === 0,
              pressed: node.hasAttribute("aria-pressed") ? node.getAttribute("aria-pressed") === "true" : null,
              box: box(node),
            })),
          }
        })
        assert.equal(state.focus, expected, phase)
        assert.equal(state.role, "toolbar")
        assert.deepEqual(state.groupRoles, ["group", "group"])
        assert.ok(state.items.filter(item => item.tab).length <= 1, phase)
        if (["disabled-enter", "disabled-space"].includes(phase)) assert.equal(state.activations, 0, phase)
        if (phase === "press-end") assert.equal(state.activations, 1, phase)
        if (phase === "repeat-end" || phase === "release-end") assert.equal(state.activations, 2, phase)
        phases.push({ phase, actions, ...state })
        if ((scenario === "horizontal" && phase === "exit-group") || (scenario === "vertical" && phase === "skip-disabled-toggle")) {
          await page.screenshot({ path: path.join(artifacts, `browser-toggle-group-toolbar-${style}-${mode}-${scenario}.png`), animations: "disabled" })
        }
      }
      assert.deepEqual(errors, [])
      reports.push({ style, mode, scenario, phases })
      await page.close()
    }
  }
  const paths = [
    "upstream/base/toggle.tsx", "upstream/base/toggle-group.tsx", "upstream/base/button.tsx",
    "upstream/styles/nova.css", "upstream/styles/vega.css", "reference/package-lock.json",
    "reference/generate.mjs", "reference/toggle-group-toolbar.html", "reference/toggle-group-toolbar.tsx",
    "reference/capture-toggle-group-toolbar.mjs",
    "reference/node_modules/@base-ui/react/toolbar/root/ToolbarRoot.mjs",
    "reference/node_modules/@base-ui/react/toolbar/group/ToolbarGroup.mjs",
    "reference/node_modules/@base-ui/react/toolbar/button/ToolbarButton.mjs",
    "reference/node_modules/@base-ui/react/toggle/Toggle.mjs",
    "reference/node_modules/@base-ui/react/toggle-group/ToggleGroup.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(paths.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/toggle-group-toolbar-browser.json"), JSON.stringify({
    browser: await browser.version(), sources, reports,
  }, null, 2) + "\n")
  console.log(reports.length + " ToggleGroup Toolbar scenes / " + reports.reduce((n, report) => n + report.phases.length, 0) + " states")
} finally {
  await browser?.close()
  await server.close()
}
