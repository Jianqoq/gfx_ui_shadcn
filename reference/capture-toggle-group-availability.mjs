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
  live: [
    ["initial"], ["entry", "focus:before", "key:Tab"], ["second", "key:ArrowRight"],
    ["modified", "key:Control+ArrowRight"], ["outside", "key:Tab"],
    ["disable-highlight", "click:disable-b"], ["skip-disabled", "focus:before", "key:Tab"],
    ["reverse-entry", "focus:after", "key:Shift+Tab"], ["focus-enabled", "click:c"],
    ["end-to-start", "key:Home"], ["skip-b-with-arrow", "key:ArrowRight"],
    ["disable-group", "click:toggle-group"], ["skip-disabled-group", "focus:before", "key:Tab"],
    ["restore-group", "click:toggle-group"], ["restore-entry", "focus:before", "key:Tab"],
    ["disable-highlight-in-focus", "key:Home", "key:ArrowRight", "script:enable-b"],
    ["resume-tab-forward", "key:Tab"],
    ["disable-before-reverse", "focus:b", "script:disable-b"],
    ["resume-tab-reverse", "key:Shift+Tab"],
    ["disable-before-reenable", "focus:c", "script:enable-b"],
    ["reenable-before-tab", "script:disable-b"],
    ["resume-tab-after-reenable", "key:Tab"],
  ],
  structure: [
    ["initial"],
    ["remove-focused-forward", "focus:c", "script:remove-c"],
    ["tab-after-remove-forward", "key:Tab"],
    ["reset-for-remove-reverse", "click:clear", "click:populate"],
    ["remove-focused-reverse", "focus:c", "script:remove-c"],
    ["tab-after-remove-reverse", "key:Shift+Tab"],
    ["reset-for-move-forward", "click:clear", "click:populate", "script:disable-b"],
    ["blur-before-move-forward", "focus:a", "script:enable-b"],
    ["move-disabled-forward", "script:move-first-last"],
    ["tab-after-move-forward", "key:Tab"],
    ["reset-for-move-reverse", "click:clear", "click:populate", "script:disable-b"],
    ["blur-before-move-reverse", "focus:a", "script:enable-b"],
    ["move-disabled-reverse", "script:move-first-last"],
    ["tab-after-move-reverse", "key:Shift+Tab"],
  ],
  blocked: [
    ["initial"], ["skip-initially-blocked", "focus:before", "key:Tab"],
    ["enable-unhighlighted", "click:enable-b"], ["skip-enabled-unhighlighted", "focus:before", "key:Tab"],
    ["make-entry", "click:b"], ["enter-enabled", "focus:before", "key:Tab"],
    ["only-enabled", "key:ArrowRight"],
  ],
  empty: [
    ["initial"], ["skip-empty", "focus:before", "key:Tab"],
    ["first-populate", "click:populate"], ["first-entry", "focus:before", "key:Tab"],
    ["last-item", "key:End"], ["outside", "key:Tab"], ["reverse", "click:reverse"],
    ["reverse-back", "click:reverse"], ["clear", "click:clear"], ["skip-cleared", "focus:before", "key:Tab"],
    ["repopulate", "click:populate"], ["retained-index-entry", "focus:before", "key:Tab"],
    ["remove-highlighted", "click:remove-c"], ["skip-out-of-range", "focus:before", "key:Tab"],
  ],
}
const screenshots = {
  live: ["skip-disabled", "restore-entry", "resume-tab-forward", "resume-tab-reverse"],
  structure: ["tab-after-remove-forward", "tab-after-move-forward"],
  blocked: ["enter-enabled"],
  empty: ["skip-empty", "retained-index-entry"],
}
const blurPhases = new Set([
  "disable-highlight-in-focus", "disable-before-reverse", "disable-before-reenable",
  "remove-focused-forward", "remove-focused-reverse", "blur-before-move-forward", "blur-before-move-reverse",
])
const resumedFocus = {
  "resume-tab-forward": "after",
  "resume-tab-reverse": "before",
  "resume-tab-after-reenable": "after",
  "tab-after-remove-forward": "after",
  "tab-after-remove-reverse": "before",
  "tab-after-move-forward": "b",
  "tab-after-move-reverse": "before",
}
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["toggle-group-availability.html"] },
  server: { host: "127.0.0.1", port: 4291, strictPort: true },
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
      const page = await browser.newPage({ viewport: { width: 480, height: 210 }, deviceScaleFactor: 1 })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      await page.goto("http://127.0.0.1:4291/toggle-group-availability.html?" + new URLSearchParams({ style, mode, scenario }))
      const id = name => page.getByTestId(name)
      await id("before").waitFor()
      await page.addStyleTag({ content: "*, *::before, *::after { transition-duration: 0s !important; }" })
      await page.evaluate(() => {
        window.availabilityIdentities = new WeakMap()
        window.availabilityNextId = 0
        return document.fonts.ready
      })
      const phases = []
      for (const [phase, ...actions] of steps) {
        for (const action of actions) {
          const [method, arg] = action.split(":")
          if (method === "key") await page.keyboard.press(arg)
          if (method === "focus") await id(arg).focus()
          if (method === "click") await id(arg).click()
          if (method === "script") await id(arg).evaluate(el => el.click())
        }
        // Registration and focus restoration can land in MutationObserver/microtask queues.
        await page.evaluate(() => new Promise(requestAnimationFrame))
        if (blurPhases.has(phase)) {
          await page.waitForFunction(() => document.activeElement === document.body)
        }
        const state = await page.evaluate(() => {
          const group = document.querySelector('[data-testid="group"]')
          const id = name => document.querySelector(`[data-testid="${name}"]`)
          const box = node => {
            const {x, y, width, height} = node.getBoundingClientRect()
            return [x, y, width, height]
          }
          return {
            role: group.getAttribute("role"), name: group.getAttribute("aria-label"),
            disabled: group.hasAttribute("data-disabled"),
            focus: document.activeElement?.getAttribute("data-testid"),
            value: JSON.parse(id("selection").dataset.values),
            boxes: Object.fromEntries(["before", "after", ...[...group.querySelectorAll("button")].map(item => item.dataset.testid)]
              .map(name => [name, box(id(name))])),
            items: [...group.querySelectorAll("button")].map(item => {
              if (!window.availabilityIdentities.has(item)) {
                window.availabilityIdentities.set(item, window.availabilityNextId++)
              }
              return {
                id: item.dataset.testid, disabled: item.disabled, tab: item.tabIndex === 0,
                pressed: item.getAttribute("aria-pressed") === "true", identity: window.availabilityIdentities.get(item),
              }
            }),
          }
        })
        assert.equal(state.role, "group")
        assert.equal(state.name, "Availability")
        if (phase in resumedFocus) assert.equal(state.focus, resumedFocus[phase], phase)
        phases.push({ phase, actions, ...state })
        if (screenshots[scenario].includes(phase)) {
          await page.screenshot({ path: path.join(artifacts, `browser-toggle-group-availability-${style}-${mode}-${phase}.png`), animations: "disabled" })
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
    "reference/generate.mjs", "reference/toggle-group-availability.html", "reference/toggle-group-availability.tsx",
    "reference/capture-toggle-group-availability.mjs",
    "reference/node_modules/@base-ui/react/toggle/Toggle.mjs",
    "reference/node_modules/@base-ui/react/toggle-group/ToggleGroup.mjs",
    "reference/node_modules/@base-ui/react/internals/composite/root/useCompositeRoot.mjs",
    "reference/node_modules/@base-ui/react/internals/composite/item/useCompositeItem.mjs",
    "reference/node_modules/@base-ui/react/internals/composite/list/CompositeList.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(paths.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/toggle-group-availability-browser.json"), JSON.stringify({
    browser: await browser.version(), sources, reports,
  }, null, 2) + "\n")
  console.log(reports.length + " ToggleGroup availability scenes / " + reports.reduce((n, report) => n + report.phases.length, 0) + " states")
} finally {
  await browser?.close()
  await server.close()
}
