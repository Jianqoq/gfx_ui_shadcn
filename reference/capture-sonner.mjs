import fs from "node:fs/promises"
import path from "node:path"
import "./generate.mjs"
import { createServer } from "vite"
import { chromium } from "playwright-core"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const aliases = Object.fromEntries(["sonner", "next-themes"].map(name => [
  name, path.join(root, "sonner-deps/node_modules", name, "dist/index.mjs")
]))
for (const entry of Object.values(aliases)) {
  await fs.access(entry).catch(() => {
    throw Error("Run npm ci --prefix reference/sonner-deps --legacy-peer-deps before capturing Sonner")
  })
}
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-sonner"),
  resolve: {alias: aliases},
  server: {port: 4231, strictPort: true, hmr: {overlay: false}},
  optimizeDeps: {entries: ["sonner.html"]},
})
const check = (ok, message) => { if (!ok) throw Error(message) }
let browser
try {
  await fs.mkdir(artifacts, {recursive: true})
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const width of [360, 820]) {
    const key = [style, mode, width].join("-")
    if (process.argv.length > 2 && !process.argv.slice(2).includes(key)) continue
    const page = await browser.newPage({viewport: {width, height: 560}, reducedMotion: "reduce"})
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const run = name => page.evaluate(name => window.sonnerDemo(name), name)
    const row = id => page.getByTestId(id)
    const state = () => page.getByTestId("state").textContent().then(JSON.parse)
    const snapshots = []
    const save = async phase => {
      const values = await page.evaluate(async () => {
        await document.fonts.ready
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
        const box = node => {
          const {x, y, width, height} = node.getBoundingClientRect()
          return {x, y, width, height}
        }
        const rows = [...document.querySelectorAll('[data-sonner-toast][data-mounted="true"][data-removed="false"]')]
        const active = document.activeElement
        return {
          focus: active?.matches("[data-sonner-toaster]") ? "viewport" : active?.dataset?.testid ?? null,
          rows: Object.fromEntries(rows.map(node => {
            const style = getComputedStyle(node)
            const parts = {title:"[data-title]",description:"[data-description]",icon:"[data-icon]",close:"[data-close-button]",action:"[data-action]",cancel:"[data-cancel]"}
            return [node.dataset.testid, {
              bounds: box(node), visible: node.dataset.visible === "true", expanded: node.dataset.expanded === "true",
              radius: style.borderTopLeftRadius, background: style.backgroundColor, foreground: style.color, border: style.borderTopColor, font: style.fontFamily,
              parts: Object.fromEntries(Object.entries(parts).flatMap(([name, selector]) => {
                const part = node.querySelector(selector)
                return part ? [[name, box(part)]] : []
              })),
            }]
          })),
        }
      })
      snapshots.push({phase, ...values})
      await page.screenshot({path: path.join(artifacts, "browser-sonner-" + key + "-" + phase + ".png")})
      return values
    }
    const load = async (placement = false) => {
      const params = new URLSearchParams({style, mode})
      if (placement) params.set("placement", "yes")
      await page.goto("http://127.0.0.1:4231/sonner.html?" + params)
      await page.waitForFunction(() => typeof window.sonnerDemo === "function")
    }
    const waitRow = id => page.waitForFunction(id => {
      const row = document.querySelector('[data-testid="' + id + '"]')
      return row?.dataset.mounted === "true" && row?.dataset.removed === "false"
    }, id)
    await load()
    check(await page.evaluate(() => document.activeElement === document.body), key + " initial focus")
    await run("save")
    await waitRow("save")
    check((await save("single")).rows.save.parts.close === undefined, "Close is opt-in")
    await run("warn")
    await waitRow("warning")
    await run("fail")
    await waitRow("error")
    const collapsed = await save("collapsed")
    check(collapsed.rows.warning.visible && !collapsed.rows.save.visible, key + " retained limit")
    const box = collapsed.rows.error.bounds
    await page.mouse.move(box.x + 65, box.y + box.height / 2)
    const expanded = await save("expanded")
    check(expanded.rows.warning.expanded && expanded.rows.warning.bounds.y < collapsed.rows.warning.bounds.y, key + " expand")
    await run("update")
    await page.waitForFunction(() => document.querySelector('[data-testid=warning] [data-description]')?.textContent.includes("Several updates"))
    await save("updated")
    await row("error").getByRole("button", {name: "Close toast"}).click()
    await row("error").waitFor({state: "detached"})
    check((await state()).dismissed === 1, key + " close callback")
    await page.getByTestId("outside").click()
    await page.mouse.move(4, 4)
    check((await save("promoted")).rows.save.visible, key + " promote retained record")
    await page.keyboard.press("Alt+t")
    const keyboard = await save("keyboard")
    check(keyboard.focus === "viewport" && keyboard.rows.warning.expanded, key + " hotkey")
    await page.keyboard.press("Escape")
    check(!(await save("escape")).rows.warning.expanded, key + " escape collapse")
    await page.keyboard.press("Alt+t")
    await row("save").getByRole("button", {name: "Undo"}).click()
    check((await state()).undo === 1 && await row("save").count() === 1, key + " prevented action")
    await page.evaluate(() => window.sonnerAllowUndoDismiss())
    // The reference dispatches updates through a zero-delay task. Flush it before clicking.
    await page.evaluate(() => new Promise(resolve => setTimeout(resolve, 30)))
    await row("save").getByRole("button", {name: "Undo"}).click()
    await row("save").waitFor({state: "detached"})
    await row("warning").getByRole("button", {name: "Cancel"}).click()
    await row("warning").waitFor({state: "detached"})
    check((await state()).undo === 2 && (await state()).cancel === 1, key + " action and cancel")
    await save("empty")
    check(await page.evaluate(() => document.activeElement === document.body), key + " empty focus origin")
    if (key === "nova-light-820") {
      await run("swipe")
      await waitRow("swipe")
      const frame = await row("swipe").boundingBox()
      await page.mouse.move(frame.x + 245, frame.y + frame.height / 2)
      await page.mouse.down()
      await page.mouse.move(frame.x + 325, frame.y + frame.height / 2, {steps: 5})
      await page.mouse.up()
      await row("swipe").waitFor({state:"detached", timeout: 5000})
      check((await state()).dismissed === 2, "Swipe dismisses once")
      await page.mouse.move(4, 4)
      await run("timeout")
      await waitRow("timed")
      await row("timed").hover()
      await page.waitForTimeout(1600)
      check((await state()).expired === 0 && await row("timed").count() === 1, "Hover pauses timeout")
      await page.mouse.move(4, 4)
      await row("timed").waitFor({state:"detached"})
      check((await state()).expired === 1, "Remaining timeout closes once")
      await run("loading")
      await waitRow("loading")
      check(await row("loading").getByRole("button", {name:"Close toast"}).count() === 0, "Loading has no close button")
      await run("loaded")
      await row("loading").getByText("Prices imported").waitFor()
      await run("dismiss")
      await row("loading").waitFor({state:"detached"})
    }
    await load()
    await page.getByTestId("outside").focus()
    await run("fail")
    await waitRow("error")
    await page.keyboard.press("Alt+t")
    await page.keyboard.press("Escape")
    await row("error").getByRole("button", {name: "Close toast"}).click()
    await row("error").waitFor({state: "detached"})
    check(await page.getByTestId("outside").evaluate(node => node === document.activeElement),
      key + " restore the original outside control")
    await load(true)
    await run("place")
    await waitRow("left")
    await waitRow("center")
    await waitRow("right")
    const placed = await save("placement")
    check(placed.rows.left.bounds.y < placed.rows.right.bounds.y, key + " placement")
    check(placed.rows.left.background !== placed.rows.center.background, key + " rich colors")
    if (key === "nova-light-820") {
      const cdp = await page.context().newCDPSession(page)
      await cdp.send("DOM.enable")
      await cdp.send("CSS.enable")
      const {root: document} = await cdp.send("DOM.getDocument")
      const {nodeId} = await cdp.send("DOM.querySelector", {nodeId: document.nodeId, selector: '[data-testid="left"] [data-title]'})
      console.log("Reference title fonts:", (await cdp.send("CSS.getPlatformFontsForNode", {nodeId})).fonts)
    }
    check(errors.length === 0, errors.join("\n"))
    await fs.writeFile(path.join(artifacts, "browser-sonner-" + key + ".json"), JSON.stringify(snapshots, null, 2))
    console.log(key + ": " + snapshots.length + " states")
    await page.close()
  }
} finally {
  await browser?.close()
  await server.close()
}
