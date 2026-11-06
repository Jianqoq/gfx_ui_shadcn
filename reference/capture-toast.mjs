import fs from "node:fs/promises"
import path from "node:path"
import "./generate.mjs"
import { createServer } from "vite"
import { chromium } from "playwright-core"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"), server: { port: 4230, strictPort: true, hmr: {overlay: false} },
  optimizeDeps: { entries: ["toast.html"] },
})
const check = (ok, message) => { if (!ok) throw Error(message) }
let browser
try {
  await fs.mkdir(artifacts, { recursive: true })
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const width of [360, 820]) {
    const key = [style, mode, width].join("-")
    if (process.argv.length > 2 && !process.argv.slice(2).includes(key)) continue
    const page = await browser.newPage({ viewport: { width, height: 560 }, reducedMotion: "reduce" })
    const errors = []
    page.on("pageerror", error => { if (!error.message.includes("ResizeObserver loop completed with undelivered notifications")) errors.push(error.message) })
    await page.goto("http://127.0.0.1:4230/toast.html?" + new URLSearchParams({ style, mode }))
    await page.waitForFunction(() => typeof window.toastDemo === "function")
    const run = name => page.evaluate(name => window.toastDemo(name), name)
    const viewport = page.locator('[data-slot="toast-viewport"]')
    const row = title => page.locator('[data-slot="toast"]').filter({has: page.getByText(title, {exact:true})})
    const state = () => page.getByTestId("state").textContent().then(JSON.parse)
    const outside = page.getByTestId("outside")
    const steps = []
    const save = async (phase, capture = false) => {
      const snapshot = await page.evaluate(async () => {
        await document.fonts.ready
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
        const viewport = document.querySelector('[data-slot="toast-viewport"]')
        await Promise.allSettled(viewport.getAnimations({subtree: true}).map(animation => animation.finished))
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
        const names = {"Backtest saved":"save","Data warning":"warning","Order rejected":"error"}
        const box = node => {
          const {x,y,width,height} = node.getBoundingClientRect()
          return {x,y,width,height}
        }
        const visible = Array.from(viewport.querySelectorAll('[data-slot="toast"]:not([data-limited]):not([data-ending-style])'))
        return {
          expanded: viewport.hasAttribute("data-expanded"),
          boxes: Object.fromEntries(visible.map(node => [names[node.querySelector('[data-slot="toast-title"]').textContent], box(node)])),
          viewport: box(viewport),
          focus: document.activeElement === viewport ? "viewport" : document.activeElement?.dataset?.testid ?? null,
        }
      })
      steps.push({phase, ...snapshot})
      if (capture) await page.screenshot({path: path.join(artifacts, "browser-toast-" + key + "-" + phase + ".png")})
      return snapshot
    }
    await run("save")
    await row("Backtest saved").waitFor()
    const one = await save("single", true)
    check(Object.keys(one.boxes).join() === "save", key + " initial")
    await run("warn")
    await run("fail")
    await row("Order rejected").waitFor()
    const collapsed = await save("collapsed", true)
    check(!collapsed.expanded && Object.keys(collapsed.boxes).join() === "error,warning", key + " limit")
    const top = collapsed.boxes.error
    await page.mouse.move(top.x + 50, top.y + top.height / 2)
    await page.waitForFunction(() => document.querySelector('[data-slot="toast-viewport"]').hasAttribute("data-expanded"))
    check((await save("expanded", true)).expanded, key + " expanded")
    await run("update")
    await page.getByText("Three price updates arrived late.", {exact:false}).waitFor()
    await save("updated", true)
    await row("Order rejected").locator('[data-slot="toast-close"]').click()
    await row("Order rejected").waitFor({state:"detached"})
    await outside.click()
    await page.mouse.move(4,4)
    const promoted = await save("promoted", true)
    check(Object.keys(promoted.boxes).join() === "warning,save", key + " promotion")
    check((await state()).closed === 1 && (await state()).removed === 1, key + " callbacks")
    await page.keyboard.press("F6")
    check((await save("keyboard")).focus === "viewport", key + " F6 focus")
    await page.keyboard.press("Shift+Tab")
    check(await outside.evaluate(node => node === document.activeElement), key + " returned focus")
    const front = await row("Data warning").boundingBox()
    await page.mouse.move(front.x + 50, front.y + front.height/2)
    await row("Backtest saved").getByRole("button", {name:"Undo"}).click()
    check((await state()).actions === 1, key + " action")
    await outside.focus()
    await page.mouse.move(4,4)
    const warning = await row("Data warning").boundingBox()
    await page.mouse.move(warning.x+72, warning.y+warning.height/2)
    await page.mouse.down()
    await page.mouse.move(warning.x+158, warning.y+warning.height/2, {steps:8})
    await page.mouse.up()
    await row("Data warning").waitFor({state:"detached"})
    await page.mouse.move(4,4)
    check(Object.keys((await save("swiped",true)).boxes).join() === "save", key + " swipe")
    await row("Backtest saved").focus()
    await page.keyboard.press("Escape")
    await row("Backtest saved").waitFor({state:"detached"})
    await save("empty")
    check(!errors.length, errors.join("\n"))
    await fs.writeFile(path.join(artifacts, "browser-toast-" + key + ".json"), JSON.stringify(steps, null, 2))
    console.log(key + ": " + steps.length + " states")
    await page.close()
  }
} finally {
  await browser?.close()
  await server.close()
}
