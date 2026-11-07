import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const cmdk = path.join(root, "command-deps/node_modules/cmdk/dist")
const entry = path.join(cmdk, "index.mjs")
await fs.access(entry).catch(() => {
  throw Error("Run npm ci --prefix reference/command-deps --legacy-peer-deps before capturing Command")
})
const { commandScore } = await import(new URL("./command-deps/node_modules/cmdk/dist/command-score.mjs", import.meta.url))
const port = 4205
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-command"),
  resolve: { alias: { cmdk: entry } },
  optimizeDeps: { entries: ["command.html"], include: ["react", "react-dom/client", "cmdk"] },
  server: { port, strictPort: true },
})
let browser
try {
  await server.listen()
  await fs.mkdir(artifacts, { recursive: true })
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const scenes = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const kind of ["inline", "policy", "scroll", "dialog"]) {
      const page = await browser.newPage({ viewport: { width: 680, height: 660 }, reducedMotion: "reduce" })
      const failures = []
      page.on("pageerror", error => failures.push(error.message))
      try {
        const close = kind === "dialog" && style === "vega"
        const q = new URLSearchParams({ style, mode, case: kind, close })
        await page.goto("http://127.0.0.1:" + port + "/command.html?" + q)
        await page.evaluate(() => document.fonts.ready)
        const phases = await exercise(page, style, mode, kind, close)
        if (failures.length) throw Error(failures.join("\n"))
        scenes.push({ style, mode, kind, close, phases })
      } finally {
        await page.close()
      }
    }
  }
  const terms = [
    ["Calendar", []], ["archive calendar", ["recent"]], ["New note", ["draft", "memo"]],
    ["GitHub: Open Repository", ["git", "version"]], ["s-w_a/p", []], ["ouch", []],
    ["foo", []], ["Österreich", ["AT"]], ["Γειά ΣΟΣ", []], ["İstanbul", ["city"]],
    ["🦀 Rust 🚀", ["ferris"]], ["power\tflow", []], ["one\u00a0two", []],
    ["中文 / 指令", ["命令"]], ["😀😎", []],
  ]
  const queries = ["", "c", "cal", "C", "ar", "memo", "git", "uc", "oo", "ff", "foo", "at", "Ö",
    "σ", "Σ", "İ", "is", "🦀", "🚀", "中文", "指", "命令", "po-f", "o t", " "]
  const scores = terms.flatMap(([value, keywords]) => queries.map(search => ({
    value, keywords, search, score: commandScore(value, search, keywords),
  })))
  await fs.writeFile(path.join(artifacts, "browser-command.json"),
    JSON.stringify({ browser: browser.version(), scenes, scores }, null, 2))
  console.log(scenes.length + " scenarios, " + scenes.flatMap(s => s.phases).length + " states, " + scores.length + " scores")
} finally {
  await browser?.close()
  await server.close()
}

async function exercise(page, style, mode, kind, close) {
  const phases = []
  const at = id => page.getByTestId(id)
  const key = input => page.keyboard.press(input)
  const search = value => at("input").fill(value)
  const command = (method, value) => page.evaluate(([method,value]) => window.commandFixture[method](value), [method,value])
  async function record(phase, screenshot = false) {
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    const snapshot = await page.evaluate(() => {
      const box = element => {
        const { x, y, width, height } = element.getBoundingClientRect()
        return { x, y, width, height }
      }
      const visible = element => element && element.getClientRects().length > 0
      const list = document.querySelector("[cmdk-list]")
      const input = document.querySelector("[cmdk-input]")
      const dialog = document.querySelector('[role="dialog"]')
      const row = document.querySelector('[cmdk-item][aria-selected="true"]')
      const active = document.getElementById(input?.getAttribute("aria-activedescendant"))
      const nodes = [...document.querySelectorAll("[data-testid]")].filter(visible)
      for (const [query, id] of [["[data-slot=command-input-wrapper]", "input-wrapper"],
          ["[data-slot=command-input-wrapper] [data-slot=input-group]", "input-group"],
          ["[cmdk-list-sizer]", "list-sizer"], ["[role=dialog]", "popup"],
          ["[data-slot=dialog-close]", "close"]]) {
        const el = document.querySelector(query)
        if (visible(el)) nodes.push([id, el])
      }
      return {
        nodes: nodes.map(value => {
          const [id, el] = Array.isArray(value) ? value : [value.dataset.testid, value]
          const css = getComputedStyle(el)
          return { id, box: box(el), role: el.getAttribute("role"),
            selected: el.getAttribute("aria-selected"), disabled: el.getAttribute("aria-disabled"),
            paint: { bg: css.backgroundColor, fg: css.color, border: css.borderColor, radius: css.borderRadius,
              shadow: css.boxShadow } }
        }),
        focus: document.activeElement?.dataset.testid ?? document.activeElement?.getAttribute("data-slot") ?? null,
        active: active?.dataset.testid ?? null,
        selected: row?.dataset.testid ?? null,
        visible: [...document.querySelectorAll("[cmdk-item]")].filter(visible).map(el => el.dataset.testid),
        query: input?.value ?? null, scroll: list?.scrollTop ?? null,
        label: dialog ? document.getElementById(dialog.getAttribute("aria-labelledby"))?.textContent : null,
        description: dialog ? document.getElementById(dialog.getAttribute("aria-describedby"))?.textContent : null,
        expanded: input?.getAttribute("aria-expanded") ?? null,
        events: [...(window.commandFixture?.journal ?? [])],
      }
    })
    phases.push({ phase, ...snapshot })
    if (screenshot) await page.screenshot({ path: path.join(artifacts, "browser-command-" + [style, mode, kind, phase].join("-") + ".png") })
  }

  if (kind === "dialog") {
    await at("open").click()
    await at("input").waitFor()
    await page.waitForTimeout(145)
    await record("open", true)
    await search("memo")
    await record("search", true)
    await key("Enter")
    await record("execute")
    if (close) await page.getByRole("button", { name: "Close" }).click()
    else await key("Escape")
    await at("input").waitFor({ state: "detached" })
    await record("closed")
    return phases
  }

  await at("input").waitFor()
  await record("initial", kind === "inline")
  await at("input").focus()
  await record("focus", kind === "inline")
  if (kind === "scroll") {
    await key("End")
    await record("end", true)
    await key("ArrowDown")
    await record("loop")
    await key("Alt+ArrowDown")
    await record("group-next")
    await key("ArrowUp")
    await record("previous")
    await search("setting 1")
    await record("filter")
    return phases
  }
  if (kind === "policy") {
    await key("ArrowUp")
    await record("controlled-select")
    await search("never")
    await record("forced-with-empty", true)
    await key("Enter")
    await record("forced-execute")
    await command("setQuery", "")
    await command("setPolicy", true)
    await record("manual-filter")
    await at("calendar").hover()
    await record("pointer-disabled")
    await key("Control+n")
    await record("vim-disabled")
    await search("x")
    await record("rejected-query")
    await key("ArrowDown")
    await record("rejected-selection")
    return phases
  }

  await key("ArrowDown")
  await record("next")
  await key("Alt+ArrowDown")
  await record("group-next")
  await key("Control+n")
  await record("vim-next")
  await key("End")
  await record("last")
  await key("ArrowDown")
  await record("loop")
  await at("preferences").hover()
  await record("hover")
  await at("preferences").click()
  await record("click")
  await search("cal")
  await record("filter", true)
  await key("ArrowDown")
  await record("filtered-next")
  await key("Enter")
  await record("execute")
  await search("")
  await record("clear")
  await search("draft")
  await record("keyword")
  await search("zzzz")
  await record("empty", true)
  await search("")
  await command("setDisabled", false)
  await page.waitForFunction(() => document.querySelector('[data-testid="calculator"]')?.getAttribute("aria-disabled") === "false")
  await key("Home")
  await key("ArrowDown")
  await record("enabled")
  return phases
}
