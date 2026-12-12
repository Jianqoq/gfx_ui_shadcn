import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const port = 4203
const entry = path.join(root, "resizable-deps/node_modules/react-resizable-panels/dist/react-resizable-panels.js")
await fs.access(entry).catch(() => {
  throw Error("Run npm ci --prefix reference/resizable-deps --legacy-peer-deps before capturing Resizable")
})
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-resizable"),
  optimizeDeps: { entries: ["resizable.html"], include: ["react", "react-dom/client", "react-resizable-panels"] },
  resolve: { alias: { "react-resizable-panels": entry } },
  server: { port, strictPort: true },
})
let browser
try {
  await server.listen()
  await fs.mkdir(artifacts, { recursive: true })
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const scenes = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const cases = [
        { orientation: "horizontal", direction: "ltr" },
        { orientation: "vertical", direction: "ltr" },
        { orientation: "horizontal", direction: "rtl" },
        { orientation: "horizontal", direction: "ltr", edges: "true" },
      ]
      for (const input of cases) {
        const page = await browser.newPage({ viewport: { width: 640, height: 360 } })
        try {
          const query = new URLSearchParams({ style, mode, ...input })
          await page.goto("http://127.0.0.1:" + port + "/resizable.html?" + query)
          page.setDefaultTimeout(5000)
          await page.waitForFunction(() => window.resizable?.group.current?.getLayout().last !== undefined)
          await page.evaluate(() => document.fonts.ready)
          scenes.push({ style, mode, ...input, phases: await exercise(page, { style, mode, ...input }) })
        } finally {
          await page.close()
        }
      }
    }
  }
  await fs.writeFile(path.join(artifacts, "browser-resizable.json"),
    JSON.stringify({ browser: browser.version(), scenes }, null, 2))
  console.log(scenes.length + " scenarios, " + scenes.flatMap(s => s.phases).length + " states")
} finally {
  await browser?.close()
  await server.close()
}

async function exercise(page, input) {
  const phases = []
  const vertical = input.orientation === "vertical"
  const rtl = input.direction === "rtl"
  const at = id => page.getByTestId(id)
  const key = value => page.keyboard.press(value)
  await page.evaluate(() => {
    const keys = window.resizable.scrollKeys = []
    document.addEventListener("keydown", event => {
      if (event.target.id === "first" && event.shiftKey && ["End", "Enter", "F6"].includes(event.key)) {
        event.preventDefault()
      }
    }, true)
    // Observe the navigation that reaches the containing viewport after the separator.
    document.addEventListener("keydown", event => {
      if (event.defaultPrevented || !event.target.matches("[data-separator]")) return
      if (event.key === " ") keys.push(event.shiftKey ? "SpacePageUp" : "SpacePageDown")
      else if (/^(Arrow(Left|Right|Up|Down)|PageUp|PageDown|Home|End)$/.test(event.key)) {
        keys.push(event.key.replace(/^Arrow/, ""))
      }
    })
  })
  async function record(phase, capture = false) {
    // ResizeObserver and imperative layout publication both settle within these two frames.
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    const snapshot = await page.evaluate(() => {
      const nodes = [...document.querySelectorAll("[data-testid]")].map(element => {
        const rect = element.getBoundingClientRect()
        const style = getComputedStyle(element)
        const num = name => {
          const value = element.getAttribute("aria-value" + name)
          return value === null ? null : Number(value)
        }
        const grip = element.matches('[data-separator]') ? element.firstElementChild : null
        return {
          id: element.dataset.testid, role: element.getAttribute("role"),
          orientation: element.getAttribute("aria-orientation"), controls: element.getAttribute("aria-controls"),
          min: num("min"), max: num("max"), value: num("now"),
          state: element.getAttribute("data-separator"), tab: element.tabIndex,
          box: { x: rect.x, y: rect.y, width: rect.width, height: rect.height },
          paint: { bg: style.backgroundColor, shadow: style.boxShadow },
          grip: grip?.getBoundingClientRect().toJSON() ?? null,
        }
      })
      const { group, primary, events } = window.resizable
      return { nodes, scrollKeys: window.resizable.scrollKeys.splice(0),
        layout: group.current.getLayout(), primary: primary.current.getSize(),
        collapsed: primary.current.isCollapsed(), focus: document.activeElement?.dataset.testid ?? null, events: [...events] }
    })
    phases.push({ phase, ...snapshot })
    if (capture) {
      const name = ["browser-resizable", input.style, input.mode, input.orientation, phase].join("-")
      await page.screenshot({ path: path.join(artifacts, name + ".png") })
    }
  }
  const position = async id => {
    const box = await at(id).boundingBox()
    if (!box) throw new Error("Missing " + id)
    return [box.x + box.width / 2, box.y + box.height / 2]
  }
  const offset = (p, d) => vertical ? [p[0], p[1] + d] : [p[0] + d, p[1]]
  const command = (method, arg) => page.evaluate(([method, arg]) => window.resizable[method](arg), [method, arg])
  const standard = !rtl && !input.edges
  await record("initial", standard)
  if (input.edges) {
    const a = await at("primary").boundingBox()
    const p = [a.x + a.width, a.y + 46]
    await page.mouse.move(...p)
    await page.mouse.down()
    await page.mouse.move(...offset(p, 31), { steps: 3 })
    await record("implicit-drag")
    await page.mouse.up()
    await record("implicit-commit")
    const b = await at("middle").boundingBox()
    const edge = [b.x + b.width, b.y + 46]
    await page.mouse.move(...edge)
    await page.mouse.down()
    await page.mouse.move(...offset(edge, -42), { steps: 4 })
    await page.mouse.up()
    await record("static-edge")
    return phases
  }
  await key("Tab")
  await record("tab", standard)
  for (const event of ["PageDown", "PageUp", "Space", "Shift+Space"]) await key(event)
  await record("parent-navigation")
  for (const event of ["End", "Enter", "F6"]) {
    await key("Shift+" + event)
    await record("veto-" + event.toLowerCase())
  }
  await key(vertical ? "ArrowRight" : "ArrowDown")
  await record("cross-arrow")
  await key(vertical ? "ArrowDown" : "ArrowRight")
  await record("arrow")
  await key("F6")
  await record("f6")
  await key("Shift+F6")
  await key("Home")
  await record("home")
  await key("End")
  await record("end")
  if (!rtl) {
    await key("Enter")
    await record("collapse")
    await key("Enter")
    await record("expand")
  }
  const p = offset(await position("first"), 4)
  await page.mouse.move(...p)
  await record("hover-expanded-hit")
  await page.mouse.down()
  await page.mouse.move(...offset(p, -24), { steps: 1 })
  await record("drag")
  await page.mouse.move(...offset(p, 17), { steps: 1 })
  await record("reverse-drag")
  await page.mouse.up()
  await record("commit")
  await page.mouse.dblclick(...await position("first"))
  await record("double-click-reset")
  await command("setWide", true)
  await record("window-resize")
  await page.evaluate(() => window.resizable.primary.current.resize(120))
  await record("imperative-pixels")
  await page.evaluate(rtl => window.resizable.group.current.setLayout(rtl ? { last: 30, middle: 20, primary: 50 } : { primary: 50, middle: 20, last: 30 }), rtl)
  await record("imperative-layout")
  await command("setDisabled", true)
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
  await key(vertical ? "ArrowDown" : "ArrowRight")
  await key("Home")
  await key("End")
  await record("disabled")
  await command("setDisabled", false)
  await command("setMiddle", false)
  await record("removed")
  await command("setMiddle", true)
  await record("restored")
  return phases
}
