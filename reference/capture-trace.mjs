import fs from "node:fs/promises"
import path from "node:path"
import { createHash } from "node:crypto"
import "./generate.mjs"
import { createServer } from "vite"
import { chromium } from "playwright-core"

const root = import.meta.dirname, repo = path.resolve(root, "..")
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs"),
  server: { port: 4224, strictPort: true } })
const tests = ["wide", "narrow", "rtl"]
const name = "data-testid"
const size = { width: 720, height: 620 }
const moveAway = page => page.mouse.move(size.width / 2, size.height - 5)
const stable = page => page.evaluate(async () => {
  await document.fonts.ready
  await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
})
const hash = async file => createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")
let browser
async function capture(page, prefix, phase, frame = true) {
  await stable(page)
  const snapshot = await page.evaluate(() => {
    const rect = element => {
      const { x, y, width, height } = element.getBoundingClientRect()
      return { x, y, width, height }
    }
    const boxes = Object.fromEntries([...document.querySelectorAll("[data-testid]")]
      .filter(element => element.getAttribute("data-testid") !== "values")
      .filter(element => element.getClientRects().length)
      .map(element => {
        const css = getComputedStyle(element)
        return [element.getAttribute("data-testid"), {
          ...rect(element), color: css.color, opacity: css.opacity, slot: element.dataset.slot ?? null,
          status: element.dataset.status ?? null, overflow: element.scrollWidth > element.clientWidth,
        }]
      }))
    for (const id of ["content", "controlled-content"]) {
      const inner = document.querySelector('[data-testid="' + id + '"] [data-slot=trace-collapsible-content-inner]')
      if (inner?.getClientRects().length) boxes[id + "-inner"] = rect(inner)
    }
    for (const id of ["trigger", "controlled-trigger"]) {
      const arrow = document.querySelector('[data-testid="' + id + '"] > [data-slot=trace-icon]')
      const rotation = getComputedStyle(arrow).rotate
      boxes[id + "-arrow"] = { ...rect(arrow), rotation }
    }
    return { boxes,
      expanded: ["trigger", "controlled-trigger"].map(id => document.querySelector('[data-testid="' + id + '"]').getAttribute("aria-expanded") === "true"),
      values: JSON.parse(document.querySelector('[data-testid="values"]').textContent),
      focus: document.activeElement?.getAttribute("data-testid"),
      decorative: [...document.querySelectorAll("[data-slot=trace-icon]")].every(icon => icon.getAttribute("aria-hidden") === "true"),
    }
  })
  if (!frame) return { phase, ...snapshot }
  const file = "artifacts/browser-trace-" + prefix + "-" + phase + ".png"
  await page.screenshot({ path: path.join(repo, file) })
  return { phase, ...snapshot, frame: file, frameSha256: await hash(file) }
}
const assert = (value, message) => { if (!value) throw Error(message) }

try {
  await fs.mkdir(path.join(repo, "artifacts"), { recursive: true })
  await server.listen()
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const scene of tests) {
      const page = await browser.newPage({ viewport: size, reducedMotion: "reduce" })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      await page.goto("http://127.0.0.1:4224/trace.html?style=" + style + "&mode=" + mode + "&scene=" + scene)
      await page.waitForFunction(() => typeof window.traceCommand === "function")
      const prefix = [style, mode, scene].join("-")
      const stages = []
      const save = async (phase, frame) => { const result = await capture(page, prefix, phase, frame); stages.push(result); return result }
      const initial = await save("initial")
      assert(initial.expanded.join() === "false,true" && initial.decorative && !initial.boxes.content, prefix + " initial")
      assert(initial.boxes.pending.opacity === "0.6" && initial.boxes.status.status === "running", prefix + " status")
      assert((await page.getByRole("img", { name: "Decorative activity icon" }).count()) === 0, prefix + " exposed decoration")
      await page.getByTestId("action").hover()
      const hovered = await save("hover")
      assert(hovered.boxes["action-line"].color !== initial.boxes["action-line"].color, prefix + " action hover")
      await page.getByTestId("action").click()
      await moveAway(page)
      await page.keyboard.press("Space")
      await page.keyboard.press("Tab")
      assert(await page.getByTestId("link").evaluate(element => element === document.activeElement), prefix + " link focus")
      await page.keyboard.press("Space")
      await page.keyboard.press("Enter")
      await page.keyboard.press("Tab")
      const focus = await save("focus")
      assert(focus.focus === "trigger" && focus.values.actions === 2 && focus.values.links === 1, prefix + " action semantics")
      await page.keyboard.press("Enter")
      await page.getByTestId("detail").waitFor()
      const opened = await save("open")
      assert(opened.expanded[0] && opened.boxes["trigger-arrow"].rotation === "90deg", prefix + " opened")
      await page.getByTestId("controlled-trigger").click()
      const veto = await save("veto", false)
      assert(veto.expanded[1] && veto.values.attempts === 1, prefix + " veto")
      await page.evaluate(() => window.traceCommand({ allow: true, status: "error" }))
      await page.getByTestId("controlled-trigger").click()
      await page.getByTestId("controlled-detail").waitFor({ state: "hidden" })
      await moveAway(page)
      const closed = await save("controlled-closed")
      assert(!closed.expanded[1] && closed.values.attempts === 2 && closed.boxes.status.status === "error", prefix + " accepted")
      assert(await page.getByTestId("controlled-detail").count() === 1, prefix + " retention")
      await page.evaluate(() => window.traceCommand({ open: true, status: "idle" }))
      await page.getByTestId("trigger").click()
      await page.getByTestId("detail").waitFor({ state: "detached" })
      await moveAway(page)
      const reset = await save("reset")
      assert(reset.expanded.join() === "false,true" && reset.boxes.status.status === null, prefix + " reset")
      if (errors.length) throw Error(errors.join("\n"))
      reports.push({ style, mode, scene, stages })
      await page.close()
      console.log(prefix + ": " + stages.length + " states")
    }
  }
  const motions = []
  for (const mode of ["light", "dark"]) for (const direction of ["ltr", "rtl"]) {
    const page = await browser.newPage({ viewport: size, reducedMotion: "no-preference" })
    await page.goto("http://127.0.0.1:4224/trace.html?style=nova&mode=" + mode + "&scene=motion")
    if (direction === "rtl") await page.locator("main").evaluate(el => el.dir = "rtl")
    await stable(page)
    const shimmer = await page.getByTestId("status-title").evaluate(el => {
      const css = getComputedStyle(el)
      const measure = document.createElement("span")
      measure.style.width = "1ch"
      measure.style.display = "block"
      el.append(measure)
      const ch = measure.getBoundingClientRect().width
      measure.remove()
      const animation = el.getAnimations()[0]
      animation.pause()
      animation.currentTime = 1000
      return { ch, name: css.animationName, duration: css.animationDuration,
        easing: css.animationTimingFunction, direction: css.animationDirection,
        image: css.backgroundImage, size: css.backgroundSize }
    })
    assert(shimmer.duration === "2s" && shimmer.easing === "linear"
      && shimmer.direction === (direction === "rtl" ? "reverse" : "normal"), "shimmer source")
    const frame = "artifacts/browser-trace-motion-" + mode + "-" + direction + ".png"
    await page.screenshot({ path: path.join(repo, frame) })
    await page.getByTestId("trigger").click()
    const timing = await page.getByTestId("content").evaluate(el => {
      const css = getComputedStyle(el)
      return { property: css.transitionProperty, duration: css.transitionDuration, easing: css.transitionTimingFunction }
    })
    assert(timing.duration === "0.2s" && timing.property === "height", "panel timing")
    await page.waitForFunction(() => document.querySelector('[data-testid="content"]').getAnimations().length === 0)
    await page.getByTestId("trigger").click()
    assert(await page.getByTestId("content").count() === 1, "exit must retain the panel")
    await page.getByTestId("content").waitFor({ state: "detached" })
    motions.push({ mode, direction, shimmer, timing, frame, frameSha256: await hash(frame) })
    await page.close()
  }
  const paths = ["upstream/base/trace.tsx", "upstream/base/collapsible.tsx", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "upstream/themes.ts", "upstream/build/shadcn-tailwind-4.23.0.css", "assets/Inter.ttf",
    "reference/generate.mjs", "reference/package-lock.json", "reference/trace.html", "reference/trace.tsx",
    "reference/capture-trace.mjs", "reference/generated/reference.css", "reference/generated/nova/trace.tsx",
    "reference/generated/vega/trace.tsx"]
  const sources = Object.fromEntries(await Promise.all(paths.map(async file => [file, await hash(file)])))
  await fs.writeFile(path.join(repo, "artifacts/trace-browser.json"), JSON.stringify({
    browser: await browser.version(), sources, reports, motions,
  }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
