import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "select-source-parts.html"
const server = await createServer({
  root,
  configLoader: "runner",
  cacheDir: path.join(root, "../artifacts/.vite-select-nested"),
  optimizeDeps: { entries: [entry] },
  server: { host: "127.0.0.1", port: 0, strictPort: false, watch: null, ws: false },
})

const click = target => ({ type: "click", target })
const key = key => ({ type: "key", key })
const enter = [click("outer-trigger"), click("inner-trigger")]
const scenarios = [
  { name: "dialog-escape", nested: "dialog", actions: [...enter, key("Escape"), key("Escape")] },
  { name: "dialog-modal-select", nested: "dialog", innerModal: true,
    actions: [...enter, key("Escape"), key("Escape")] },
  { name: "dialog-tab", nested: "dialog", actions: [...enter, key("Tab"), key("Tab")] },
  { name: "dialog-outside", nested: "dialog",
    actions: [enter[0], { type: "held-click", target: "inner-trigger" }, { type: "outside" }, { type: "outside" }] },
  { name: "dialog-quick-outside", nested: "dialog",
    actions: [enter[0], { type: "quick-click", target: "inner-trigger" }, { type: "outside" }, { type: "outside" }] },
  { name: "dialog-held-escape", nested: "dialog", held: true,
    actions: [...enter, key("Escape"), key("Escape")] },
  { name: "dialog-held-release", nested: "dialog", held: true,
    actions: [...enter, key("Escape"), { type: "release" }, key("Escape")] },
  { name: "select-escape", nested: "select", actions: [...enter, key("Escape"), key("Escape")] },
]

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const results = []
  for (const style of ["nova", "vega"]) {
    for (const scenario of scenarios) {
      const page = await browser.newPage({ viewport: { width: 900, height: 680 } })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      const params = new URLSearchParams({ style, nested: scenario.nested })
      if (scenario.held) params.set("held", "")
      if (scenario.innerModal) params.set("inner-modal", "")
      await page.goto(new URL(`${entry}?${params}`, server.resolvedUrls.local[0]).href)
      await page.getByTestId("outer-trigger").waitFor()
      await page.evaluate(style => {
        document.body.classList.add(`style-${style}`)
        const colors = getComputedStyle(document.querySelector("main"))
        for (const name of colors) {
          if (name.startsWith("--")) document.body.style.setProperty(name, colors.getPropertyValue(name))
        }
      }, style)
      const checkpoints = []
      for (const action of [{ type: "initial" }, ...scenario.actions]) {
        switch (action.type) {
          case "click": await page.getByTestId(action.target).click(); break
          case "held-click": {
            const { x, y, width, height } = await page.getByTestId(action.target).boundingBox()
            await page.mouse.move(x + width / 2, y + height / 2)
            await page.mouse.down()
            // Let the source's deferred document mouseup listener attach before release.
            await page.evaluate(() => new Promise(resolve => setTimeout(resolve, 16)))
            await page.mouse.up()
            break
          }
          case "quick-click": {
            const { x, y, width, height } = await page.getByTestId(action.target).boundingBox()
            // Both pointer events occur before SelectTrigger's zero-delay timer can run.
            await page.clock.install()
            await page.clock.pauseAt(new Date(Date.now() + 1000))
            await page.mouse.click(x + width / 2, y + height / 2)
            await page.clock.resume()
            break
          }
          case "key": await page.keyboard.press(action.key); break
          case "outside": await page.mouse.click(60, 48); break
          case "release": await page.evaluate(() => document.dispatchEvent(new CustomEvent("select-nested-release"))); break
          case "initial": break
          default: throw new Error(`Unknown nested Select action ${action.type}`)
        }
        checkpoints.push(await page.evaluate(async () => {
          const wait = async () => {
            for (let i = 0; i < 4; i++) await new Promise(requestAnimationFrame)
          }
          await wait()
          for (const animation of document.getAnimations()) {
            if (animation.playState === "running") animation.finish()
          }
          await wait()
          const find = id => document.querySelector(`[data-testid="${id}"]`)
          const expanded = layer => {
            const trigger = find(`${layer}-trigger`)
            return trigger?.checkVisibility() ? trigger.getAttribute("aria-expanded") === "true" : null
          }
          const shown = layer => find(`${layer}-popup`)?.checkVisibility({
            opacityProperty: true, visibilityProperty: true,
          }) ?? false
          return {
            outerExpanded: expanded("outer"),
            innerExpanded: expanded("inner"),
            outerVisible: shown("outer"),
            innerVisible: shown("inner"),
            focus: document.activeElement?.getAttribute("data-testid") ?? null,
            ...JSON.parse(find("nested-state").textContent),
          }
        }))
      }
      assert.deepEqual(errors, [])
      if (scenario.name.endsWith("outside")) {
        const canceled = checkpoints[3].events.some(event => event.reason === "cancel-open")
        assert.equal(canceled, scenario.name === "dialog-quick-outside")
      }
      results.push({ style, ...scenario, checkpoints })
      console.log(`${style}/${scenario.name} ${checkpoints.map(c =>
        `${c.outerVisible ? "O" : "-"}${c.innerVisible ? "I" : "-"}:${c.focus ?? "-"}`).join(" ")}`)
      await page.close()
    }
  }
  await fs.writeFile(path.join(root, "../tests/fixtures/select-nested-browser.json"),
    JSON.stringify(results, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
