import fs from "node:fs/promises"
import path from "node:path"
import { createHash } from "node:crypto"
import "./generate.mjs"
import { createServer } from "vite"
import { chromium } from "playwright-core"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"), server: { port: 4226, strictPort: true },
  resolve: { alias: { "@/registry/bases/base/hooks/use-mobile": path.join(repo, "upstream/build/use-mobile.ts") } },
})
const select = process.argv.slice(2)
const check = (ok, message, state) => {
  if (!ok) throw Error(message + (state ? ": " + JSON.stringify(state) : ""))
}
const assets = path.join(repo, "artifacts")
let browser
try {
  await fs.mkdir(assets, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const scene of ["icon", "floating", "inset", "offcanvas", "inline"]) {
    const key = [style, mode, scene].join("-")
    if (select.length && !select.includes(key)) continue
    const page = await browser.newPage({ viewport: { width: 960, height: 540 }, reducedMotion: "reduce" })
    const errors = []
    page.on("pageerror", e => errors.push(e.message))
    await page.goto("http://127.0.0.1:4226/sidebar.html?" + new URLSearchParams({ style, mode, scene }))
    const id = name => page.getByTestId(name)
    const waitMobile = value => page.waitForFunction(expected =>
      JSON.parse(document.querySelector('[data-testid="values"]')?.textContent ?? "{}").isMobile === expected, value)
    await id("overview").waitFor()
    const states = []
    const save = async (phase, image = false) => {
      const data = await page.evaluate(async () => {
        await document.fonts.ready
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
        const items = new Map(Array.from(document.querySelectorAll("[data-testid]")).map(node => [node.dataset.testid, node]))
        const popup = document.querySelector('[data-mobile="true"]')
        if (popup) items.set("mobile", popup)
        const gap = document.querySelector('[data-slot="sidebar-gap"]')
        if (gap) items.set("gap", gap)
        const tooltip = document.querySelector('[data-slot="tooltip-content"]')
        if (tooltip) items.set("tooltip", tooltip)
        const boxes = Object.fromEntries(Array.from(items).filter(([, node]) => node.getClientRects().length).map(([id, node]) => {
          const { x, y, width, height } = node.getBoundingClientRect()
          const css = getComputedStyle(node)
          return [id, { x, y, width, height, opacity: +css.opacity, radius: css.borderRadius }]
        }))
        return {
          values: JSON.parse(items.get("values").textContent), boxes, focus: document.activeElement?.dataset?.testid ?? null,
          scrollTop: items.get("scroll")?.scrollTop ?? 0,
          modal: popup?.getAttribute("role") === "dialog" && !!popup.getAttribute("aria-labelledby") && !!popup.getAttribute("aria-describedby"),
        }
      })
      const state = { phase, ...data }
      if (image) {
        const file = "artifacts/browser-sidebar-" + key + "-" + phase + ".png"
        const png = await page.screenshot({ path: path.join(repo, file) })
        state.frame = { file, sha256: createHash("sha256").update(png).digest("hex") }
      }
      states.push(state)
      return state
    }
    const expected = scene === "inline" ? 220 : 256
    const expanded = await save("expanded", true)
    check(scene === "offcanvas" ? expanded.boxes.main.width === 960 - expected : expanded.boxes.main.x === expected, key + " expanded gap", expanded)
    check(expanded.boxes.overview.height === 32 && expanded.boxes.projects.height === 28 && expanded.boxes.settings.height === 48, key + " menu sizes", expanded)
    await id("overview").hover()
    const hovered = await save("hover-action", true)
    check(hovered.boxes.actions.opacity === 1, key + " hover reveal", hovered)
    await id("actions").click()
    check((await save("activated-action")).values.actions === 1, key + " accessory click")
    const overview = expanded.boxes.overview
    await page.mouse.move(overview.x + 24, overview.y + 86)
    await page.mouse.wheel(0, 160)
    await page.waitForFunction(() => document.querySelector('[data-testid="scroll"]').scrollTop > 0)
    await save("scrolled", true)
    await page.mouse.wheel(0, -800)
    await id("toggle").click()
    const collapsed = await save("collapsed", true)
    check(collapsed.values.open === false, key + " desktop toggle")
    if (scene === "inline") {
      check(collapsed.boxes.main.x === 220 && collapsed.boxes.recent, key + " inline remains", collapsed)
    } else if (scene === "offcanvas") {
      check(collapsed.boxes.main.width === 960 && collapsed.boxes.overview.x > 960, key + " offcanvas collapse", collapsed)
      await page.mouse.click(957, 500)
      check((await save("rail-open")).values.open === true, key + " edge rail")
      await page.keyboard.press("Control+b")
      check((await save("rail-closed")).values.open === false, key + " desktop shortcut")
    } else {
      check(collapsed.boxes.overview.width === 32 && !collapsed.boxes.actions && !collapsed.boxes.recent, key + " icon collapse", collapsed)
      await id("overview").hover()
      const tip = page.locator('[data-slot="tooltip-content"]:visible')
      try {
        await tip.waitFor({ timeout: 3000 })
      } catch (error) {
        throw Error(key + " tooltip did not appear " + JSON.stringify(await page.evaluate(() => {
          const trigger = document.querySelector('[data-testid="overview"]')
          const b = trigger.getBoundingClientRect()
          return { trigger: trigger.outerHTML, tip: document.querySelector('[data-slot="tooltip-content"]')?.outerHTML,
            hits: document.elementsFromPoint(b.x + b.width / 2, b.y + b.height / 2).slice(0, 4).map(e => [e.dataset.slot, e.dataset.testid]),
            bodyClass: document.body.className }
        })), {cause: error})
      }
      await save("tooltip", true)
    }
    await page.mouse.move(468, 400)
    await page.setViewportSize({ width: 620, height: 540 })
    await waitMobile(true)
    const narrow = await save("narrow")
    check(narrow.values.isMobile && !narrow.values.openMobile, key + " narrow state", narrow)
    if (scene === "inline") {
      check(narrow.boxes.overview && !narrow.boxes.mobile, key + " narrow inline remains", narrow)
    } else {
      check(!narrow.boxes.overview && !narrow.boxes.mobile, key + " closed mobile", narrow)
      await id("toggle").click()
      const sheet = page.getByRole("dialog", { name: "Sidebar" })
      await sheet.waitFor()
      const mobile = await save("mobile", true)
      check(mobile.modal && mobile.boxes.mobile.width === 465 && mobile.values.openMobile && mobile.boxes.recent, key + " mobile Sheet", mobile)
      await page.setViewportSize({ width: 680, height: 540 })
      const capped = await save("mobile-capped")
      check(capped.boxes.mobile.width === 384 && capped.values.openMobile, key + " Sheet capped width", capped)
      await page.keyboard.press("Escape")
      await sheet.waitFor({ state: "detached" })
      const closed = await save("mobile-closed")
      check(!closed.boxes.mobile && !closed.values.openMobile && closed.focus === "toggle", key + " Esc and focus return", closed)
      await page.keyboard.press("Control+b")
      await sheet.waitFor()
      check((await save("mobile-shortcut")).values.openMobile, key + " mobile shortcut")
      await page.setViewportSize({ width: 960, height: 540 })
      await waitMobile(false)
      const wide = await save("wide-again")
      check(!wide.values.open && wide.values.openMobile && !wide.boxes.mobile, key + " independent branch state", wide)
      await page.setViewportSize({ width: 620, height: 540 })
      await waitMobile(true)
      await sheet.waitFor()
      const restored = await save("mobile-restored")
      check(restored.boxes.mobile && restored.values.openMobile, key + " remembered mobile state", restored)
    }
    check(errors.length === 0, key + " browser exceptions", errors)
    await fs.writeFile(path.join(assets, "browser-sidebar-" + key + ".json"), JSON.stringify({ key, states }, null, 2))
    console.log("Sidebar " + key + ": " + states.length + " validated browser states")
    await page.close()
  }
} finally {
  await browser?.close()
  await server.close()
}
