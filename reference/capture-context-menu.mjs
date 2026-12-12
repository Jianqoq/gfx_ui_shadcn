import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const port = 4199
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"), configLoader: "native",
  cacheDir: path.join(artifacts, "context-menu-vite-cache"),
  optimizeDeps: { entries: ["context-menu.html"] }, server: { port, strictPort: true },
})
const point = { x: 105, y: 64 }
const edge = { x: 603, y: 381 }
let browser

function address(style, mode, direction) {
  return "http://127.0.0.1:" + port + "/context-menu.html?style=" + style + "&mode=" + mode
    + "&direction=" + direction
}

async function record(page, phase, phases, capture) {
  await page.waitForTimeout(125)
  await page.evaluate(async () => {
    const popups = document.querySelectorAll('[data-testid="menu"], [data-testid="submenu"]')
    await Promise.allSettled([...popups].flatMap((popup) => popup.getAnimations().map((a) => a.finished)))
  })
  const state = await page.evaluate(() => {
    const byId = (element) => element?.dataset.testid ?? null
    const nodes = [...document.querySelectorAll("[data-testid]")].map((element) => {
      const box = element.getBoundingClientRect()
      const css = getComputedStyle(element)
      return {
        id: byId(element), role: element.getAttribute("role"), tabIndex: element.tabIndex,
        expanded: element.getAttribute("aria-expanded"), checked: element.getAttribute("aria-checked"),
        disabled: element.getAttribute("aria-disabled"), hidden: Boolean(element.closest('[aria-hidden="true"],[inert]')),
        highlighted: element.hasAttribute("data-highlighted"), side: element.dataset.side ?? null,
        labelledBy: byId(document.getElementById(element.getAttribute("aria-labelledby"))),
        box: { x: box.x, y: box.y, width: box.width, height: box.height },
        paint: { radius: css.borderRadius, padding: css.padding, opacity: css.opacity, shadow: css.boxShadow },
      }
    })
    return { focus: byId(document.activeElement), events: [...window.contextMenuEvents], nodes }
  })
  phases.push({ phase, ...state })
  if (capture) await page.screenshot({ path: path.join(artifacts, "browser-context-menu-" + capture + "-" + phase + ".png") })
}

async function desktop(page, style, mode, direction) {
  const capture = direction === "ltr" ? style + "-" + mode : undefined
  await page.goto(address(style, mode, direction))
  const at = (id) => page.getByTestId(id)
  await at("zone").waitFor()
  await page.evaluate(() => document.fonts.ready)
  const phases = []
  const key = (value) => page.keyboard.press(value)
  const right = (location = point) => page.mouse.click(location.x, location.y, { button: "right" })
  const emit = (phase, image) => record(page, phase, phases, image ? capture : undefined)
  const openSub = direction === "rtl" ? "ArrowLeft" : "ArrowRight"
  const closeSub = direction === "rtl" ? "ArrowRight" : "ArrowLeft"
  await emit("closed")
  await page.mouse.click(192, 114)
  await emit("left-click")
  await page.mouse.move(point.x, point.y)
  await page.mouse.down({ button: "right" })
  await emit("right-down")
  await page.mouse.up({ button: "right" })
  await at("menu").waitFor()
  await emit("right-open", true)
  await at("copy").hover()
  await emit("hover")
  await key("Tab")
  await emit("row-tab")
  await key("ArrowDown")
  await key("Enter")
  await emit("disabled")
  await key("ArrowDown")
  await emit("destructive")
  await key("ArrowDown")
  await key("Space")
  await emit("checkbox")
  await key("End")
  await key("a")
  await key("Enter")
  await emit("radio")
  await key("End")
  await key(openSub)
  await emit("submenu", true)
  await key(closeSub)
  await emit("submenu-back")
  await key(openSub)
  await key("Escape")
  await emit("submenu-escape")
  await key("Escape")
  await emit("escape")
  await right(edge)
  await at("menu").waitFor()
  await emit("edge-open", true)
  await key("Tab")
  await emit("tab")
  if (await at("menu").isVisible()) await key("Escape")
  await at("menu").waitFor({ state: "hidden" })
  await emit("edge-escape")
  await at("zone").focus()
  await key("Shift+F10")
  await emit("keyboard")
  if (await at("menu").isVisible()) await key("Escape")
  await at("menu").waitFor({ state: "hidden" })
  await at("zone").focus()
  await key("ContextMenu")
  await emit("context-key")
  if (await at("menu").isVisible()) await key("Escape")
  await at("menu").waitFor({ state: "hidden" })
  const drag = async (from, to) => {
    await page.mouse.move(from.x, from.y)
    await page.mouse.down({ button: "right" })
    await page.mouse.move(to.x, to.y)
    await page.mouse.up({ button: "right" })
  }
  await drag(point, { x: 440, y: 350 })
  await emit("drag-outside")
  await drag(point, edge)
  await at("menu").waitFor()
  await emit("drag-between-regions")
  await at("copy").hover()
  await page.mouse.down({ button: "right" })
  await at("delete").hover()
  await page.mouse.up({ button: "right" })
  await emit("right-drag-across-rows")
  await key("Escape")
  await emit("drag-return")
  await right({ x: 192, y: 114 })
  await at("menu").waitFor()
  await emit("child-right")
  await key("Escape")
  await at("menu").waitFor({ state: "hidden" })
  await emit("child-return")
  await at("zone-content").evaluate(el => { el.style.transform = "translate(-41px, -22.25px)" })
  await key("Control+Shift+F10")
  await emit("child-unmatched-chord")
  for (const [shortcut, phase] of [["Shift+F10", "child-shift-f10"], ["ContextMenu", "child-menu-key"]]) {
    await key(shortcut)
    await at("menu").waitFor()
    await emit(phase, phase === "child-shift-f10")
    await key("Escape")
    await emit(phase + "-return")
  }
  await right()
  await at("menu").waitFor()
  await at("outside").click({ force: true })
  await emit("outside")
  if (await at("menu").isVisible()) await key("Escape")
  await at("menu").waitFor({ state: "hidden" })
  await right()
  await at("menu").waitFor()
  await key("End")
  await key(openSub)
  await at("submenu").waitFor()
  await right({ x: 61, y: 184 })
  await emit("second-right")
  if (await at("menu").isVisible()) await key("Escape")
  await at("menu").waitFor({ state: "hidden" })
  await page.evaluate(() => window.disableContextMenu(true))
  await at("zone-content").focus()
  await key("Shift+F10")
  await emit("disabled-child-key")
  await right()
  await emit("root-disabled")
  await page.evaluate(() => window.disableContextMenu(false))
  await right()
  await at("menu").waitFor()
  await page.evaluate(() => window.disableContextMenu(true))
  await emit("disabled-open")
  await key("Escape")
  await emit("disabled-escape")
  return { direction, phases }
}

async function touch() {
  const page = await browser.newPage({ viewport: { width: 640, height: 420 }, hasTouch: true })
  try {
    await page.goto(address("nova", "light", "ltr"))
    await page.getByTestId("zone").waitFor()
    const client = await page.context().newCDPSession(page)
    const send = (type, touchPoints) => client.send("Input.dispatchTouchEvent", { type, touchPoints })
    const phases = []
    await send("touchStart", [point])
    await page.waitForTimeout(210)
    await record(page, "before-long-press", phases)
    await page.getByTestId("menu").waitFor()
    await record(page, "long-press", phases)
    await send("touchEnd", [])
    await record(page, "long-press-released", phases)
    await page.keyboard.press("Escape")
    await page.getByTestId("menu").waitFor({ state: "hidden" })
    await send("touchStart", [point])
    await page.waitForTimeout(40)
    await send("touchMove", [{ x: point.x + 24, y: point.y }])
    await page.waitForTimeout(550)
    await send("touchEnd", [])
    await record(page, "after-move", phases)

    await send("touchStart", [point])
    await page.waitForTimeout(55)
    await send("touchEnd", [])
    await page.waitForTimeout(510)
    await record(page, "after-short-tap", phases)

    await send("touchStart", [point])
    await page.waitForTimeout(70)
    await send("touchMove", [{ x: point.x + 8, y: point.y + 8 }])
    await page.waitForTimeout(510)
    await record(page, "diagonal-within-limit", phases)
    await send("touchEnd", [])
    if (await page.getByTestId("menu").isVisible()) {
      await page.keyboard.press("Escape")
      await page.getByTestId("menu").waitFor({ state: "hidden" })
    }

    const first = { ...point, id: 0 }
    const second = { x: point.x, y: point.y + 16, id: 1 }
    await send("touchStart", [first])
    await page.waitForTimeout(95)
    await send("touchStart", [first, second])
    await page.waitForTimeout(510)
    await record(page, "overlapping-contact", phases)
    await send("touchEnd", [])
    return phases
  } finally {
    await page.close()
  }
}

try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true,
  })
  await fs.mkdir(artifacts, { recursive: true })
  const reports = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const page = await browser.newPage({ viewport: { width: 640, height: 420 } })
      const errors = []
      page.on("pageerror", (error) => errors.push(error.message))
      const scenes = []
      for (const direction of ["ltr", "rtl"]) {
        scenes.push(await desktop(page, style, mode, direction))
      }
      if (errors.length) throw Error(errors.join("\n"))
      reports.push({ style, mode, scenes })
      console.log(style + "/" + mode + ": " + scenes.map((scene) => scene.phases.length).join("/") + " browser states")
      await page.close()
    }
  }
  const longPress = await touch()
  await fs.writeFile(path.join(artifacts, "browser-context-menu.json"), JSON.stringify({ browser: browser.version(), reports, longPress }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
