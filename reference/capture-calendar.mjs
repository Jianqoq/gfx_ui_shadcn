import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const entry = path.join(root, "calendar-deps/node_modules/react-day-picker/dist/esm/index.js")
await fs.access(entry).catch(() => {
  throw Error("Run npm ci --prefix reference/calendar-deps --legacy-peer-deps before capturing Calendar")
})
const port = 4206
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-calendar"),
  resolve: { alias: { "react-day-picker": entry } },
  optimizeDeps: { entries: ["calendar.html"], include: ["react", "react-dom/client", "react-day-picker"] },
  server: { port, strictPort: true },
})
let browser
try {
  await server.listen()
  await fs.mkdir(artifacts, { recursive: true })
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const scenes = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const kind of ["single", "range", "rtl", "dropdown", "static"]) {
      const width = kind === "rtl" ? 680 : 880
      const page = await browser.newPage({ viewport: { width, height: 640 }, reducedMotion: "reduce", timezoneId: "UTC" })
      const failures = []
      page.on("pageerror", error => failures.push(error.message))
      try {
        const q = new URLSearchParams({ style, mode, case: kind })
        await page.goto("http://127.0.0.1:" + port + "/calendar.html?" + q)
        await page.evaluate(() => document.fonts.ready)
        const phases = await exercise(page, style, mode, kind)
        if (failures.length) throw Error(failures.join("\n"))
        scenes.push({ style, mode, kind, width, phases })
      } finally {
        await page.close()
      }
    }
  }
  await fs.writeFile(path.join(artifacts, "browser-calendar.json"),
    JSON.stringify({ browser: browser.version(), scenes }, null, 2))
  console.log(scenes.length + " scenes, " + scenes.flatMap(s => s.phases).length + " states")
} finally {
  await browser?.close()
  await server.close()
}

async function exercise(page, style, mode, kind) {
  const phases = []
  const calendar = page.getByTestId("calendar")
  const day = (date, month = 0) => calendar.locator(".rdp-month").nth(month).locator('[data-day="' + date + '"]').first().locator("button")
  const previous = () => calendar.getByRole("button", {name: "Go to the Previous Month"})
  const next = () => calendar.getByRole("button", {name: "Go to the Next Month"})
  const key = name => page.keyboard.press(name)
  async function record(phase, screenshot = false) {
    await page.evaluate(async () => {
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
      // The fixture has no perpetual animation. Sample the recipe after its native CSS transitions.
      await Promise.all(document.getAnimations().map(animation => animation.finished.catch(() => {})))
    })
    const snapshot = await page.evaluate(() => {
      const root = document.querySelector('[data-testid="calendar"]')
      const nodes = []
      const focus = document.activeElement
      let focused = null
      const add = (id, el, data = {}) => {
        if (!el || !el.getClientRects().length) return
        const {x,y,width,height} = el.getBoundingClientRect()
        const paint = getComputedStyle(el)
        if (focus === el) focused = id
        nodes.push({id, box:{x,y,width,height}, name:el.getAttribute("aria-label"), text:el.textContent,
          bg:paint.backgroundColor, fg:paint.color, radius:paint.borderRadius,
          hidden:paint.visibility === "hidden", ...data})
      }
      add("calendar", root, { direction:getComputedStyle(root).direction })
      for (const [q,id] of [[".rdp-button_previous","previous"], [".rdp-button_next","next"]]) {
        const b = root.querySelector(q)
        add(id,b,{disabled:b?.getAttribute("aria-disabled")==="true",tab:b?.tabIndex??null})
      }
      const months = [...root.querySelectorAll(".rdp-month")]
      for (const [i, m] of months.entries()) {
        const prefix = "month-" + i
        const grid = m.querySelector('[role="grid"]')
        add(prefix, m)
        add(prefix + ".caption", m.querySelector(".rdp-month_caption"))
        add(prefix + ".grid", grid)
        for (const [selector,id] of [[".rdp-months_dropdown","month-dropdown"], [".rdp-years_dropdown","year-dropdown"]]) {
          const field = m.querySelector(selector)
          if (!field) continue
          add(prefix+"."+id+"-frame", field.parentElement)
          add(prefix+"."+id, field, {tab:field.tabIndex, value:field.value,
            disabled:field.disabled, options:[...field.options].map(o=>[o.value,o.text,o.disabled])})
        }
        const rows = [...m.querySelectorAll(".rdp-week")]
        for (const [j,row] of rows.entries()) {
          add(prefix+".week-"+j, row)
          const wn = row.querySelector(".rdp-week_number")
          add(prefix+".week-number-"+j, wn)
        }
        const weekdays = m.querySelector(".rdp-weekdays")
        add(prefix+".weekdays", weekdays)
        for (const [j,wd] of [...(weekdays?.children ?? [])].entries()) {
          add(prefix+".weekday-"+j, wd)
        }
        for (const c of m.querySelectorAll('[role="gridcell"]')) {
          const id = prefix + "." + c.dataset.day
          const b = c.querySelector("button")
          add(id, c, { outside: !!c.dataset.outside, today: !!c.dataset.today,
            selected: c.getAttribute("aria-selected")==="true", disabled:!!c.dataset.disabled, logicalFocus:!!c.dataset.focused })
          add(id+".button", b, {tab:b?.tabIndex??null, disabled:b?.disabled??false,
            range:[b?.dataset.rangeStart==="true",b?.dataset.rangeMiddle==="true",b?.dataset.rangeEnd==="true"]})
        }
      }
      add("footer",root.querySelector(".rdp-footer"))
      return { nodes, focus:focused, events:[...window.calendarEvents] }
    })
    phases.push({ phase, ...snapshot })
    if (screenshot) await page.screenshot({ path: path.join(artifacts, ["browser-calendar",style,mode,kind,phase].join("-")+".png") })
  }

  await calendar.waitFor()
  await record("initial", true)
  if (kind === "single") {
    await day("2025-10-20").focus()
    await record("selected-focus")
    await key("ArrowRight")
    await record("next-day")
    // The pinned wrapper updates DayPicker focus but drops its button ref.
    // Record that state, then focus the same day before testing activation.
    await day("2025-10-21").focus()
    await key("Enter")
    await record("select", true)
    await day("2025-10-21").focus()
    await key("Enter")
    await record("clear")
    await day("2025-10-24").focus()
    await key("ArrowRight")
    await record("skip-weekend")
    await day("2025-10-27").focus()
    await key("PageDown")
    await record("next-month-key", true)
    await previous().click()
    await record("previous-button")
    await next().click()
    await record("next-button")
  } else if (kind === "range") {
    await day("2025-10-12").click()
    await record("restart")
    await day("2025-10-16").click()
    await record("exclude")
    await day("2025-10-19").click()
    await record("complete", true)
    await day("2025-10-20").hover()
    await record("hover")
  } else if (kind === "rtl") {
    await day("2026-01-13", 1).focus()
    await key("ArrowLeft")
    await record("rtl-arrow")
    await day("2026-01-14", 1).focus()
    await key("Enter")
    await record("max-resets", true)
    await day("2026-01-14", 1).focus()
    await key("Enter")
    await record("min-holds")
    await key("Home")
    await record("week-start")
  } else if (kind === "dropdown") {
    await calendar.getByRole("combobox",{ name:"Choose the Year" }).selectOption("2026")
    await record("year", true)
    await calendar.getByRole("combobox",{ name:"Choose the Month" }).selectOption("0")
    await record("month")
    await next().click()
    await record("limit", true)
  } else {
    await next().click()
    await record("next", true)
  }
  return phases
}
