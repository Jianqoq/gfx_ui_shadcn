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
  cacheDir: path.join(root, "../artifacts/.vite-select-manual-unmount"),
  optimizeDeps: { entries: [entry] },
  server: { host: "127.0.0.1", port: 0, strictPort: false, watch: null, ws: false },
})

const cases = [
  { name: "cold", preserve: true, actions: [
    "initial", "release", "open", "close", "open", "close-in-flight", "release",
    "release", "open", "release", "close", "release",
  ] },
  { name: "prewarmed", warm: true, preserve: true, actions: [
    "initial", "release", "open", "close", "release", "open", "release", "close", "release",
  ] },
  { name: "return-focus", actions: ["initial", "open", "close", "release", "open"] },
  { name: "callback-cold", callback: "accept", preserve: true,
    actions: ["initial", "open", "escape", "open", "escape"] },
  { name: "callback-return-focus", callback: "accept",
    actions: ["initial", "open", "escape", "open"] },
  { name: "callback-warm", callback: "accept", warm: true,
    actions: ["initial", "open", "escape", "open"] },
  { name: "callback-canceled", callback: "cancel", preserve: true,
    actions: ["initial", "open", "escape", "close", "release"] },
  { name: "callback-deferred", callback: "defer", preserve: true,
    actions: ["initial", "open", "escape", "close", "release"] },
]

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const records = []
  for (const style of ["nova", "vega"]) {
    for (const spec of cases) {
      const page = await browser.newPage({ viewport: { width: 760, height: 640 } })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      const query = new URLSearchParams({
        "popup-phases": "", "manual-unmount": "", style,
        "final-focus": spec.preserve ? "preserve" : "default",
      })
      if (spec.callback) query.set("release-on-close", spec.callback)
      await page.goto(new URL(`${entry}?${query}`, server.resolvedUrls.local[0]).href)
      const trigger = page.getByRole("combobox")
      await trigger.waitFor()
      await page.evaluate(style => {
        const column = document.querySelector(`.style-${style}`)
        const current = getComputedStyle(column)
        document.body.classList.add(`style-${style}`)
        for (const name of current) {
          if (name.startsWith("--")) document.body.style.setProperty(name, current.getPropertyValue(name))
        }
      }, style)
      await page.addStyleTag({ content: `
        [data-slot=select-content] { animation-duration: 3000ms !important; }
      ` })
      if (spec.warm) await trigger.focus()
      const slots = await page.evaluateHandle(() => new Map())
      const frames = []
      for (const action of spec.actions) {
        if (action === "escape") await page.keyboard.press("Escape")
        frames.push(await page.evaluate(async ({ action, slots }) => {
          const popup = () => document.querySelector("[data-slot=select-content]")
          const waitFrames = async () => {
            for (let frame = 0; frame < 4; frame++) await new Promise(requestAnimationFrame)
          }
          if (action === "release") {
            document.dispatchEvent(new CustomEvent("select-fixture-unmount"))
          } else if (action !== "initial" && action !== "escape") {
            document.dispatchEvent(new CustomEvent("select-fixture-open", { detail: action === "open" }))
          }
          await waitFrames()
          if (action !== "close-in-flight") {
            for (const animation of popup()?.getAnimations() ?? []) animation.finish()
            await waitFrames()
          }
          const element = popup()
          if (element && !slots.has(element)) slots.set(element, slots.size + 1)
          const requests = document.querySelector('[data-testid="select-close-requests"]')
          return {
            action,
            identity: slots.get(element) ?? null,
            open: document.querySelector('[role="combobox"]').getAttribute("aria-expanded") === "true",
            value: document.querySelector("[data-slot=select-value]").textContent,
            painted: element?.checkVisibility({ opacityProperty: true, visibilityProperty: true }) ?? false,
            pointer: element ? getComputedStyle(element).pointerEvents : null,
            ending: element?.hasAttribute("data-ending-style") ?? false,
            animating: element?.getAnimations().some(animation => animation.playState === "running") ?? false,
            focus: document.activeElement?.getAttribute("data-slot") ?? null,
            complete: JSON.parse(document.querySelector('[data-testid="select-completions"]').value || "[]"),
            ...(requests && { requests: JSON.parse(requests.value || "[]") }),
          }
        }, { action, slots }))
      }
      await slots.dispose()
      assert.deepEqual(errors, [])
      assert.ok(frames.filter(frame => frame.action === "close-in-flight").every(frame => frame.animating))
      records.push({
        style, name: spec.name, warm: Boolean(spec.warm), preserve: Boolean(spec.preserve),
        ...(spec.callback && { callback: spec.callback }), frames,
      })
      console.log(`${style}/${spec.name}: ${frames.map(frame => `${frame.action}:${frame.identity ?? "-"}:${frame.focus ?? "-"}:${frame.complete.map(Number).join("")}`).join(" ")}`)
      await page.close()
    }
  }
  await fs.writeFile(
    path.join(root, "../tests/fixtures/select-manual-unmount-browser.json"),
    JSON.stringify(records, null, 2) + "\n",
  )
} finally {
  await browser?.close()
  await server.close()
}
