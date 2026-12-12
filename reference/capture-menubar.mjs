import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"
import { captureMotion } from "./menubar-motion.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const port = 4201
// The pinned installer inlines the same cn-menu-translucent recipe only for the
// translucent color option. Keep the isolated fixture rule equivalent.
const styleSource = await fs.readFile(path.join(root, "../upstream/styles/nova.css"), "utf8")
const glassStart = styleSource.indexOf("  .cn-menu-translucent {")
if (glassStart === -1) throw new Error("Missing pinned glass menu recipe")
const glassEnd = styleSource.indexOf("  }", glassStart) + 3
const glassRule = styleSource.slice(glassStart, glassEnd)
await fs.writeFile(path.join(root, "generated/menubar-glass.css"),
  '@reference "./reference.css";' + String.fromCharCode(10)
  + glassRule.replace(".cn-menu-translucent", "[data-menu-glass] .cn-menu-translucent"))
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-menubar"),
  optimizeDeps: {
    entries: ["menubar.html"],
    include: ["react", "react-dom/client", "@base-ui/react/menubar", "@base-ui/react/menu"],
  },
  server: { port, strictPort: true },
})
let browser
try {
  await server.listen()
  await fs.mkdir(artifacts, { recursive: true })
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const reports = []
  const motion = process.argv.includes("--motion")
  const actions = process.argv.includes("--actions")
  for (const variant of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      if (actions) {
        for (const direction of ["ltr", "rtl"]) {
          const page = await browser.newPage({ viewport: { width: 640, height: 420 } })
          try {
            const query = new URLSearchParams({ style: variant, mode, direction, actions: "true" })
            await page.goto("http://127.0.0.1:" + port + "/menubar.html?" + query)
            const events = await checkActions(page, direction)
            reports.push({ variant, mode, direction, events })
          } finally {
            await page.close()
          }
        }
        continue
      }
      if (motion) {
        const page = await browser.newPage({ viewport: { width: 640, height: 420 } })
        try {
          reports.push(await captureMotion(page, "http://127.0.0.1:" + port, variant, mode))
        } finally {
          await page.close()
        }
        continue
      }
      const scenes = []
      for (const input of [
        { direction: "ltr", orientation: "horizontal", modal: "true", loop: "true" },
        { direction: "rtl", orientation: "horizontal", modal: "true", loop: "true" },
        { direction: "ltr", orientation: "horizontal", modal: "false", loop: "true" },
        { direction: "ltr", orientation: "vertical", modal: "true", loop: "false" },
        { direction: "ltr", orientation: "horizontal", modal: "true", loop: "true", glass: "true" },
        { direction: "ltr", orientation: "horizontal", modal: "true", loop: "true", inverted: "true" },
        { direction: "ltr", orientation: "horizontal", modal: "true", loop: "true", inverted: "true", glass: "true" },
      ]) {
        const page = await browser.newPage({ viewport: { width: 640, height: 420 } })
        try {
          const query = new URLSearchParams({ style: variant, mode, ...input })
          await page.goto("http://127.0.0.1:" + port + "/menubar.html?" + query)
          page.setDefaultTimeout(4500)
          await page.getByTestId("bar").waitFor()
          await page.evaluate(() => document.fonts.ready)
          const phases = await exercise(page, input, variant, mode)
          scenes.push({ ...input, phases })
        } finally {
          await page.close()
        }
      }
      reports.push({ variant, mode, scenes })
      console.log(variant + "/" + mode + ": " + scenes.map(s => s.phases.length).join(", ") + " phases")
    }
  }
  const output = actions ? "browser-menubar-actions.json" : motion ? "browser-menubar-motion.json" : "browser-menubar.json"
  await fs.writeFile(path.join(artifacts, output), JSON.stringify({ browser: browser.version(), reports }, null, 2))
  if (motion) console.log(`${reports.length} Menubar motion profiles captured`)
  if (actions) console.log(`${reports.length} Menubar action profiles verified`)
} finally {
  await browser?.close()
  await server.close()
}

async function checkActions(page, direction) {
  page.setDefaultTimeout(4500)
  const at = id => page.getByTestId(id)
  const focused = id => page.waitForFunction(id => document.activeElement?.dataset.testid === id, id)
  const press = key => page.keyboard.press(key)
  const forward = direction === "ltr" ? "ArrowRight" : "ArrowLeft"
  await at("before").focus()
  await press("Tab")
  await focused("file")
  await press(forward)
  await page.getByText("Updated", { exact: true }).waitFor()
  await focused("edit")
  assert.deepEqual(await at("bar").getByRole("menuitem").evaluateAll(items =>
    items.filter(item => item.tabIndex === 0).map(item => item.dataset.testid)), ["edit"])
  await press("Home")
  await focused("file")
  await press("ArrowDown")
  await focused("open")
  await press("End")
  await focused("more")
  await press(forward)
  await focused("csv")
  await press(forward)
  await focused("edit-menu")
  await at("export-menu").waitFor({ state: "hidden" })
  await at("file-menu").waitFor({ state: "hidden" })
  await press("Escape")
  await focused("edit")
  await at("file").click()
  await focused("file-menu")
  await press("Escape")
  await focused("file")
  const events = await page.evaluate(() => window.menubarEvents)
  assert.deepEqual(events.filter(event => event.startsWith("author:")),
    ["author:key", "author:down", "author:click"])
  await at("file-menu").waitFor({ state: "hidden" })
  await at("file").hover()
  await page.mouse.down()
  await at("open").waitFor()
  await page.waitForTimeout(220)
  await at("open").hover()
  await page.mouse.up()
  await at("file-menu").waitFor({ state: "hidden" })
  await at("file").hover()
  await page.mouse.down()
  await at("open").waitFor()
  await at("edit").hover({ force: true })
  await at("grid").waitFor()
  await page.waitForTimeout(220)
  await at("grid").hover()
  await page.mouse.up()
  await page.waitForFunction(() => document.querySelector('[data-testid="grid"]')?.getAttribute("aria-checked") === "true")
  const journal = await page.evaluate(() => window.menubarEvents)
  assert.equal(journal.filter(event => event === "open").length, 1)
  assert.equal(journal.filter(event => event === "grid:true").length, 1)
  return journal
}

async function exercise(page, input, variant, mode) {
  const phases = []
  const at = (id) => page.getByTestId(id)
  const key = (value) => page.keyboard.press(value)
  const next = input.orientation === "vertical" ? "ArrowDown" : input.direction === "rtl" ? "ArrowLeft" : "ArrowRight"
  const back = input.orientation === "vertical" ? "ArrowUp" : input.direction === "rtl" ? "ArrowRight" : "ArrowLeft"
  const open = input.orientation === "vertical" ? "ArrowRight" : "ArrowDown"
  const subOpen = input.direction === "rtl" ? "ArrowLeft" : "ArrowRight"
  const capture = input.direction === "ltr" && input.orientation === "horizontal" && input.modal === "true"
  async function record(phase, screenshot = false) {
    await page.waitForTimeout(115)
    const snapshot = await page.evaluate(() => {
      const id = (element) => element?.dataset.testid ?? null
      const nodes = [...document.querySelectorAll("[data-testid]")].map((element) => {
        const box = element.getBoundingClientRect()
        const css = getComputedStyle(element)
        const backdrop = getComputedStyle(element, "::before")
        return {
          id: id(element), role: element.getAttribute("role"), tab: element.tabIndex,
          expanded: element.getAttribute("aria-expanded"), checked: element.getAttribute("aria-checked"),
          disabled: element.getAttribute("aria-disabled") === "true" || element.disabled === true,
          orientation: element.getAttribute("aria-orientation"),
          labelledBy: id(document.getElementById(element.getAttribute("aria-labelledby"))),
          hidden: Boolean(element.closest('[aria-hidden="true"],[inert]')), side: element.dataset.side ?? null,
          box: { x: box.x, y: box.y, width: box.width, height: box.height },
          paint: { bg: css.backgroundColor, fg: css.color, radius: css.borderRadius,
            filter: backdrop.backdropFilter, border: css.borderWidth, animation: css.animationName },
        }
      })
      return { focus: id(document.activeElement), events: [...window.menubarEvents], nodes }
    })
    phases.push({ phase, ...snapshot })
    if (capture && screenshot) {
      const theme = variant + "-" + mode + (input.inverted ? "-inverted" : "") + (input.glass ? "-glass" : "")
      await page.screenshot({ path: path.join(artifacts, "browser-menubar-" + theme + "-" + phase + ".png") })
    }
  }

  await record("closed")
  await at("before").focus()
  await key("Tab")
  await record("tab")
  await key(next)
  await record("next")
  await key(next)
  await record("skip-disabled")
  await key(next)
  await record("wrap")
  await key("Home")
  await record("home")
  await key(open)
  await record("keyboard-open", true)
  await key("End")
  await record("last-item")
  await key(subOpen)
  await record("submenu", true)
  await key("Escape")
  await record("submenu-escape")
  await key("Escape")
  await record("escape")
  await at("file").hover()
  const file = await at("file").boundingBox()
  await page.mouse.down()
  await record("pointer-down")
  await page.mouse.up()
  await record("pointer-open")
  await at("edit").hover({ force: true })
  await record("hover-edit", true)
  if (await at("grid").count()) await at("grid").click({ force: true })
  await record("checkbox")
  if (await at("spacious").count()) await at("spacious").click({ force: true })
  await record("radio")
  await at("help").hover({ force: true })
  await record("hover-help")
  await key("Tab")
  await at("help-menu").waitFor({ state: "hidden" })
  await record("exit-tab")
  await page.mouse.click(file.x + file.width / 2, file.y + file.height / 2)
  // A second click may arrive before the first open has painted and toggle the popup off.
  await at("file-menu").waitFor({ state: "visible" })
  await record("reopen")
  await key(subOpen)
  await record("keyboard-switch")
  await key("Escape")
  await at("file").focus()
  await key("Enter")
  await record("enter-open")
  await at("after").click({ force: true })
  await record("outside")
  const filePoint = { x: file.x + file.width / 2, y: file.y + file.height / 2 }
  await page.mouse.click(filePoint.x, filePoint.y)
  await record("toggle-open")
  await page.mouse.down()
  await record("toggle-held")
  await page.mouse.up()
  await record("toggle-release")
  await page.mouse.down()
  await at("open").waitFor()
  const item = await at("open").boundingBox()
  await page.waitForTimeout(220)
  await page.mouse.move(item.x + item.width / 2, item.y + item.height / 2)
  await page.mouse.up()
  await record("drag-select")
  await page.mouse.move(filePoint.x, filePoint.y)
  await page.mouse.down()
  await at("file-menu").waitFor()
  await page.mouse.move(510, 310)
  await page.mouse.up()
  await record("drag-cancel")
  await page.evaluate(() => window.disableMenubar(true))
  await at("before").focus()
  await key("Tab")
  await record("bar-disabled")
  return phases
}
