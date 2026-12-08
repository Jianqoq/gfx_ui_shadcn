import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const port = 4197
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  configLoader: "native",
  cacheDir: path.join(artifacts, "dropdown-menu-vite-cache"),
  optimizeDeps: { entries: ["dropdown-menu.html"] },
  server: { port, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  await fs.mkdir(artifacts, { recursive: true })
  const reports = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const page = await browser.newPage({ viewport: { width: 640, height: 420 } })
      const errors = []
      page.on("pageerror", (error) => errors.push(error.message))
      const at = (id) => page.getByTestId(id)
      const reportsForTheme = []
      for (const { modal, direction } of [
        { modal: true, direction: "ltr" },
        { modal: false, direction: "ltr" },
        { modal: true, direction: "rtl" },
      ]) {
        await page.goto("http://127.0.0.1:" + port + "/dropdown-menu.html?style=" + style + "&mode=" + mode + "&modal=" + modal + "&direction=" + direction)
        await at("trigger").waitFor()
        await page.evaluate(() => document.fonts.ready)
        const phases = []
        const record = async (phase, screenshot = false) => {
          await page.waitForTimeout(140)
          await page.evaluate(async () => {
            const popups = document.querySelectorAll('[data-testid="menu"],[data-testid="submenu"]')
            await Promise.allSettled([...popups].flatMap((popup) => popup.getAnimations().map((a) => a.finished)))
          })
          const state = await page.evaluate(() => {
            const name = (element) => element?.dataset?.testid ?? null
            const nodes = [...document.querySelectorAll("[data-testid]")].map((element) => {
              const bounds = element.getBoundingClientRect()
              const css = getComputedStyle(element)
              return {
                id: name(element), role: element.getAttribute("role"), tabIndex: element.tabIndex,
                expanded: element.getAttribute("aria-expanded"), disabled: element.getAttribute("aria-disabled"),
                checked: element.getAttribute("aria-checked"), active: element.hasAttribute("data-highlighted"),
                labelledBy: name(document.getElementById(element.getAttribute("aria-labelledby"))),
                box: { x: bounds.x, y: bounds.y, width: bounds.width, height: bounds.height },
                appearance: {
                  radius: css.borderRadius, padding: css.padding, background: css.backgroundColor, color: css.color,
                  opacity: css.opacity, shadow: css.boxShadow, fontSize: css.fontSize, lineHeight: css.lineHeight,
                },
              }
            })
            return { focus: name(document.activeElement), events: [...window.menuEvents], nodes }
          })
          phases.push({ phase, ...state })
          if (screenshot) {
            await page.screenshot({ path: path.join(artifacts, "browser-dropdown-menu-" + style + "-" + mode + "-" + phase + ".png") })
          }
        }
        const key = (value) => page.keyboard.press(value)
        const submenu = direction === "ltr" ? "ArrowRight" : "ArrowLeft"
        const parent = direction === "ltr" ? "ArrowLeft" : "ArrowRight"
        await record("closed")
        await at("trigger").click()
        await record("pointer-open", modal && direction === "ltr")
        await at("copy").hover()
        await record("pointer-highlight")
        await key("ArrowDown")
        await record("disabled-key")
        await key("Enter")
        await record("disabled-enter")
        await key("ArrowDown")
        await record("destructive-key", modal && direction === "ltr")
        await key("ArrowDown")
        await key("Space")
        await record("checkbox-toggle")
        await key("End")
        await key("a")
        await record("typeahead")
        await key("Enter")
        await record("radio-select")
        await key("End")
        await key(submenu)
        await record("submenu-key", modal && direction === "ltr")
        await key(parent)
        await record("submenu-back")
        await key(submenu)
        await key("Escape")
        await record("submenu-escape")
        if (await at("menu").isVisible()) await key("Escape")
        await record("root-escape")
        await at("trigger").focus()
        await key("ArrowUp")
        await record("keyboard-last")
        await key("ArrowDown")
        await record("keyboard-wrap")
        await key("Enter")
        await record("activate")
        await at("trigger").click()
        await at("more").hover()
        await at("submenu").waitFor()
        await record("submenu-hover")
        if (await at("submenu").isVisible()) {
          await at("export").click()
          await record("submenu-activate")
        } else {
          await key("Escape")
        }
        await at("trigger").click()
        // Modal outside press can be caught by a backdrop, so send coordinates.
        const outside = await at("outside").boundingBox()
        await page.mouse.click(outside.x + outside.width / 2, outside.y + outside.height / 2)
        await record("outside")
        await at("trigger").click()
        await page.waitForFunction(() => document.activeElement?.dataset.testid === "menu")
        await key("Tab")
        await record("tab")
        await at("trigger").click()
        await page.waitForFunction(() => document.activeElement?.dataset.testid === "menu")
        await at("copy").hover()
        await key("Shift+Tab")
        await record("shift-tab")
        reportsForTheme.push({ modal, direction, phases })
      }
      if (errors.length) throw Error(errors.join("\n"))
      reports.push({ style, mode, scenes: reportsForTheme })
      console.log(style + "/" + mode + ": " + reportsForTheme.map((scene) => scene.phases.length).join("/") + " browser states")
      await page.close()
    }
  }
  await fs.writeFile(path.join(artifacts, "browser-dropdown-menu.json"), JSON.stringify({ browser: browser.version(), reports }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
