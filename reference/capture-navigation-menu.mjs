import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const port = 4202
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-navigation-menu"),
  optimizeDeps: {
    entries: ["navigation-menu.html"],
    include: ["react", "react-dom/client", "@base-ui/react/navigation-menu"],
  },
  server: { port, strictPort: true },
})
let browser
try {
  await server.listen()
  await fs.mkdir(artifacts, { recursive: true })
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const reports = []
  const cases = [
    { direction: "ltr", orientation: "horizontal" },
    { direction: "rtl", orientation: "horizontal" },
    { direction: "ltr", orientation: "vertical" },
    { direction: "ltr", orientation: "horizontal", edge: "true" },
  ]
  for (const variant of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const scenes = []
      for (const input of cases) {
        const page = await browser.newPage({ viewport: { width: 640, height: 420 } })
        try {
          const query = new URLSearchParams({ style: variant, mode, ...input })
          await page.goto("http://127.0.0.1:" + port + "/navigation-menu.html?" + query)
          page.setDefaultTimeout(5000)
          await page.getByTestId("nav").waitFor()
          await page.evaluate(() => document.fonts.ready)
          const phases = await exercise(page, input, variant + "-" + mode)
          scenes.push({ ...input, phases })
        } finally {
          await page.close()
        }
      }
      reports.push({ variant, mode, scenes })
      console.log(variant + "/" + mode + ": " + scenes.map(s => s.phases.length).join(", ") + " phases")
    }
  }
  await fs.writeFile(path.join(artifacts, "browser-navigation-menu.json"),
    JSON.stringify({ browser: browser.version(), reports }, null, 2))
} finally {
  await browser?.close()
  await server.close()
}

async function exercise(page, input, label) {
  const phases = []
  const at = id => page.getByTestId(id)
  const key = value => page.keyboard.press(value)
  const vertical = input.orientation === "vertical"
  const next = vertical ? "ArrowDown" : input.direction === "rtl" ? "ArrowLeft" : "ArrowRight"
  const previous = vertical ? "ArrowUp" : input.direction === "rtl" ? "ArrowRight" : "ArrowLeft"
  const open = vertical ? "ArrowRight" : "ArrowDown"
  const defaultScene = !vertical && !input.edge && input.direction === "ltr"
  const point = async (id) => {
    const box = await at(id).boundingBox()
    if (!box) throw new Error("Missing target " + id)
    return [box.x + box.width / 2, box.y + box.height / 2]
  }
  const move = async (id, steps = 1) => page.mouse.move(...await point(id), { steps })
  const click = async (id) => page.mouse.click(...await point(id))
  const settle = () => page.waitForTimeout(385)
  async function record(phase, screenshot = false) {
    const snapshot = await page.evaluate(() => {
      const id = element => element?.dataset.testid ?? null
      const trigger = document.querySelector('[data-base-ui-navigation-menu-trigger][aria-expanded="true"]')
      const popup = document.getElementById(trigger?.getAttribute("aria-controls"))
      const positioner = popup?.parentElement
      const entries = Array.from(document.querySelectorAll("[data-testid]"), element => [id(element), element])
      if (popup) entries.push(["popup", popup])
      if (positioner) entries.push(["positioner", positioner])
      const nodes = entries.map(([id, element]) => {
        const box = element.getBoundingClientRect()
        const css = getComputedStyle(element)
        return {
          id, tag: element.tagName.toLowerCase(), role: element.getAttribute("role"),
          expanded: element.getAttribute("aria-expanded"), current: element.getAttribute("aria-current"),
          controls: element.getAttribute("aria-controls") === popup?.id,
          disabled: element.disabled === true || element.getAttribute("aria-disabled") === "true",
          visible: !element.closest("[hidden],[inert]") && css.visibility !== "hidden" && box.width > 0 && box.height > 0,
          tab: element.tabIndex, direction: element.dataset.activationDirection ?? null,
          side: element.dataset.side ?? null,
          box: { x: box.x, y: box.y, width: box.width, height: box.height },
          paint: { bg: css.backgroundColor, fg: css.color, radius: css.borderRadius, opacity: css.opacity },
        }
      })
      return { focus: id(document.activeElement), events: [...window.navigationMenuEvents], nodes }
    })
    phases.push({ phase, ...snapshot })
    if (screenshot && defaultScene) {
      await page.screenshot({ path: path.join(artifacts, "browser-navigation-menu-" + label + "-" + phase + ".png") })
    }
  }

  await record("closed")
  await at("before").focus()
  await key("Tab")
  await record("tab")
  for (const phase of ["next", "skip-disabled", "no-wrap"]) {
    await key(next)
    await record(phase)
  }
  await key("Home")
  await record("home")
  await key(previous)
  await key(previous)
  await key(open)
  await settle()
  await record("keyboard-open", true)
  await key("ArrowDown")
  await record("content-next")
  await key("Escape")
  await settle()
  await record("escape")
  await key("Tab")
  await record("tab-next-trigger")
  await key(open)
  await settle()
  await record("guide-keyboard-open")
  await key("Shift+Tab")
  await record("back-to-trigger")
  await key("Tab")
  await record("tab-into-popup")
  for (const phase of ["tab-second-link", "tab-third-link", "tab-next-item"]) {
    await key("Tab")
    await record(phase)
  }
  await at("after").focus()
  await settle()
  await record("focus-out")

  await move("explore")
  await page.waitForTimeout(80)
  await record("hover-open")
  if (!vertical) {
    await click("explore")
    await settle()
    await record("patient-click")
    await move("guides")
    await settle()
    await record("hover-switch", true)
    const [x] = await point("guides")
    const box = await at("guides").boundingBox()
    await page.mouse.move(x, box.y + box.height + 4, { steps: 5 })
    await move("start", 5)
    await record("hover-bridge")
    await click("releases")
    await settle()
    await record("link-stays-open")
    await click("examples")
    await settle()
    await record("link-closes")
    await move("explore")
    await settle()
    await page.evaluate(() => window.growNavigationMenu())
    await settle()
    await record("content-resized")
    await click("after")
    await settle()
    await record("outside-press")
  }
  return phases
}
