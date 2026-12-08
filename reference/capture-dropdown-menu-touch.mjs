import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const port = 4229
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"), configLoader: "native",
  cacheDir: path.join(artifacts, "dropdown-touch-vite-cache"),
  optimizeDeps: { entries: ["dropdown-menu.tsx"] },
  server: { port, strictPort: true },
})
let browser

async function measure(style, mode, direction, modal) {
  const page = await browser.newPage({ viewport: { width: 640, height: 420 }, hasTouch: true, reducedMotion: "reduce" })
  const at = id => page.getByTestId(id)
  const states = []
  try {
    await page.goto(`http://127.0.0.1:${port}/dropdown-menu.html?style=${style}&mode=${mode}&modal=${modal}&direction=${direction}`)
    const state = async operation => {
      const current = await page.evaluate(async () => {
        const node = id => document.querySelector(`[data-testid="${id}"]`)
        await document.fonts.ready
        await Promise.allSettled([node("menu"), node("submenu")]
          .flatMap(popup => popup?.getAnimations().map(animation => animation.finished) ?? []))
        return {
          focus: document.activeElement?.dataset?.testid ?? null,
          open: node("trigger").getAttribute("aria-expanded") === "true",
          checked: node("grid")?.getAttribute("aria-checked") ?? null,
          alphabetical: node("alphabetical")?.getAttribute("aria-checked") ?? null,
          submenu: node("more")?.getAttribute("aria-expanded") === "true",
          events: [...window.menuEvents],
        }
      })
      states.push({ operation, ...current })
      return current
    }
    await at("trigger").tap()
    await at("menu").waitFor()
    await page.getByRole("group", { name: "Editing" }).waitFor()
    const open = await state("open")
    assert(open.open)
    await at("disabled").tap({ force: true })
    const disabled = await state("disabled")
    assert(disabled.open && !disabled.events.includes("disabled"), JSON.stringify(disabled))
    await at("grid").tap()
    const grid = await state("checkbox")
    assert(grid.open && grid.checked === "false" && grid.events.includes("grid:false"))
    await at("alphabetical").tap()
    const radio = await state("radio")
    assert(radio.open && radio.alphabetical === "true" && radio.events.includes("order:alphabetical"))
    await at("more").tap()
    await at("submenu").waitFor()
    assert((await state("submenu")).submenu)
    await at("export").tap()
    await at("menu").waitFor({ state: "hidden" })
    const closed = await state("select")
    assert(!closed.open && closed.events.includes("export"))
    return { style, mode, direction, modal, states }
  } finally {
    await page.close()
  }
}

try {
  await fs.mkdir(artifacts, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true })
  const profiles = []
  const profileFilter = process.argv.slice(2)
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"])
    for (const [direction, modal] of [["ltr", true], ["ltr", false], ["rtl", true]]) {
      const key = `${style}-${mode}-${direction}-${modal ? "modal" : "nonmodal"}`
      if (profileFilter.length && !profileFilter.includes(key)) continue
      try {
        profiles.push(await measure(style, mode, direction, modal))
      } catch (error) {
        throw new Error(`Chromium Dropdown Menu touch profile failed: ${key}`, { cause: error })
      }
    }
  const report = { chromium: browser.version(), profiles }
  await fs.writeFile(path.join(artifacts, "browser-dropdown-menu-touch.json"), JSON.stringify(report, null, 2) + "\n")
  console.log(`${profiles.length} Chromium Dropdown Menu touch profiles verified`)
} finally {
  await browser?.close()
  await server.close()
}
