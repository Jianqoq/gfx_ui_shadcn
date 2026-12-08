import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import { captureRailHold } from "./code-block-rail.mjs"
import { captureNestedSelection } from "./code-block-nested.mjs"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const testCopy = Boolean(process.env.SHADCN_TEST_CLIPBOARD)
const testDrag = Boolean(process.env.SHADCN_TEST_CODE_DRAG)
const testRail = Boolean(process.env.SHADCN_TEST_CODE_RAIL)
const testNested = Boolean(process.env.SHADCN_TEST_CODE_NESTED)
const port = 4215
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-code-block"),
  optimizeDeps: { entries: ["code-block.html"], include: ["react", "react-dom/client"] },
  server: { port, strictPort: true },
})
let browser
try {
  await server.listen()
  await fs.mkdir(artifacts, { recursive: true })
  browser = await chromium.launch({ channel: "chrome", headless: true, ignoreDefaultArgs: ["--hide-scrollbars"] })
  const scenes = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const kinds = testDrag || testRail || testNested ? ["plain", "vertical"] : ["plain", "sectioned", "diff", "vertical", "rtl", "empty"]
    for (const kind of kinds) {
      const page = await browser.newPage({ viewport: { width: 520, height: 390 }, reducedMotion: "reduce" })
      const failures = []
      page.on("pageerror", error => failures.push(error.message))
      try {
        if (testCopy) await page.addInitScript(() => {
          // Observe the real component's Clipboard API calls in an isolated page.
          let content = ""
          Object.defineProperty(navigator, "clipboard", { value: {
            readText: async () => content,
            writeText: async text => { content = text },
          } })
        })
        const q = new URLSearchParams({ style, mode, case: kind })
        if (testRail) q.set("rail", "1")
        await page.goto("http://127.0.0.1:" + port + "/code-block.html?" + q)
        await page.evaluate(() => document.fonts.ready)
        const result = testNested ? { nested: await captureNestedSelection(page, kind) }
          : testRail ? { hold: await captureRailHold(page, kind) }
            : { phases: testDrag ? await dragSelection(page, kind) : await exercise(page, style, mode, kind) }
        if (failures.length) throw Error(failures.join("\n"))
        scenes.push({ style, mode, kind, ...result })
      } finally {
        await page.close()
      }
    }
  }
  const file = testNested ? "browser-code-block-nested.json" : testRail ? "browser-code-block-rail.json"
    : testDrag ? "browser-code-block-drag.json" : "browser-code-block.json"
  await fs.writeFile(path.join(artifacts, file),
    JSON.stringify({ browser: browser.version(), scenes }, null, 2))
  console.log(testNested ? `${scenes.length} nested selection scenes`
    : testRail ? `${scenes.length} thin scrollbar hold scenes`
      : scenes.length + " Code Block scenes, " + scenes.flatMap(s => s.phases).length + " states")
} finally {
  await browser?.close()
  await server.close()
}

async function dragSelection(page, kind) {
  const pre = page.getByTestId("block").locator("pre")
  await pre.waitFor()
  const vertical = kind === "vertical"
  const geometry = await pre.evaluate(e => {
    const box = e.getBoundingClientRect()
    return { left: box.left, top: box.top, width: e.clientWidth, height: e.clientHeight }
  })
  const extent = vertical ? geometry.height : geometry.width
  const point = distance => vertical ? [geometry.left + 29, geometry.top + distance]
    : [geometry.left + distance, geometry.top + 22]
  const phases = []
  async function read() {
    return pre.evaluate((e, vertical) => ({
      offset: vertical ? e.scrollTop : e.scrollLeft,
      maximum: vertical ? e.scrollHeight - e.clientHeight : e.scrollWidth - e.clientWidth,
      selected: String(getSelection()),
    }), vertical)
  }
  const record = async phase => {
    const state = await read()
    phases.push({ phase, state })
    return state
  }
  const edge = phase => page.waitForFunction(({ vertical, phase }) => {
    const pre = document.querySelector("pre")
    const offset = vertical ? pre.scrollTop : pre.scrollLeft
    const maximum = vertical ? pre.scrollHeight - pre.clientHeight : pre.scrollWidth - pre.clientWidth
    if (phase === "end") return maximum > 0 && offset === maximum
    if (phase === "reverse") return offset > 0 && offset < maximum
    return offset > 0
  }, { vertical, phase }, { timeout: 2000 })
  await page.mouse.move(...point(vertical ? 22 : 29))
  await page.mouse.down()
  try {
    await page.mouse.move(...point(extent / 2), { steps: 3 })
    const middle = await record("center")
    if (middle.offset !== 0 || !middle.selected) throw Error("Center drag did not select without scrolling")
    await page.mouse.move(...point(extent - 8))
    await edge("forward")
    await record("near-edge")
    await page.mouse.move(...point(extent / 2))
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    const returned = await record("reentered")
    await page.waitForTimeout(120)
    const settled = await record("reentered-held")
    if (returned.offset !== settled.offset || returned.selected !== settled.selected) {
      throw Error("Dragging back inside did not stop scrolling")
    }
    await page.mouse.move(...point(extent - 1))
    await edge("end")
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    const end = await record("edge-held")
    const suffix = vertical ? "event 13  complete" : "--nocapture"
    if (!end.selected.includes(suffix)) throw Error(`Selection did not extend to ${suffix}: ${end.selected}`)
    await page.mouse.move(...point(19))
    await edge("reverse")
    await record("reverse")
  } finally {
    await page.mouse.up()
  }
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
  const released = await record("released")
  await page.waitForTimeout(120)
  const held = await record("released-held")
  if (held.offset !== released.offset || held.selected !== released.selected) {
    throw Error("Releasing the pointer did not settle the current selection")
  }
  return phases
}

async function exercise(page, style, mode, kind) {
  const block = page.getByTestId("block")
  const pre = block.locator("pre")
  const phases = []
  await pre.waitFor()
  const cdp = await page.context().newCDPSession(page)
  await cdp.send("DOM.enable")
  await cdp.send("CSS.enable")
  const {root} = await cdp.send("DOM.getDocument")
  const {nodeId} = await cdp.send("DOM.querySelector", {nodeId: root.nodeId, selector: 'pre code'})
  const {fonts} = await cdp.send("CSS.getPlatformFontsForNode", {nodeId})
  async function record(phase, screenshot = false) {
    await page.evaluate(async () => {
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
      await Promise.all(document.getAnimations().filter(a => a.timeline instanceof DocumentTimeline)
        .map(a => a.finished.catch(() => {})))
    })
    const state = await pre.evaluate(pre => {
      const root = pre.closest('[data-testid="block"]')
      const code = pre.querySelector("code")
      const names = ["header", "title", "actions", "copy-button", "content", "footer"]
      const box = node => {
        const { x, y, width, height } = node.getBoundingClientRect()
        return { x, y, width, height }
      }
      const nodes = Object.fromEntries(names.flatMap(name => {
        const node = root.querySelector('[data-slot="code-block-' + name + '"]')
        return node ? [[name, box(node)]] : []
      }))
      nodes.block = box(root)
      nodes.code = box(code)
      const rows = Array.from(code.querySelectorAll('[data-slot="code-block-line"]'), node => ({
        box: box(node), text: box(node.querySelector('[data-slot="code-block-line-content"]')),
        variant: node.dataset.variant,
        background: getComputedStyle(node).backgroundColor,
      }))
      const slotText = name => root.querySelector('[data-slot="code-block-' + name + '"]')?.textContent ?? null
      const lines = [...code.querySelectorAll('[data-slot="code-block-line-content"]')]
      const source = lines.length
        ? lines.map(line => line.textContent === "\n" ? "" : line.textContent).join("\n")
        : code.textContent
      const p = getComputedStyle(pre)
      const action = root.querySelector('[data-slot="code-block-actions"]')
      const copy = root.querySelector('[data-slot="code-block-copy-button"]')
      const announcement = copy?.nextElementSibling
      if (copy && (announcement?.getAttribute("aria-live") !== "polite" || announcement.tabIndex >= 0)) {
        throw Error("Copy feedback must be an independent polite live region")
      }
      const active = document.activeElement
      return {
        nodes, rows, wrap: pre.hasAttribute("data-wrap"), numbered: pre.hasAttribute("data-numbered"),
        lineHeight: parseFloat(p.lineHeight), font: p.fontFamily, scrollbar: [pre.offsetWidth - pre.clientWidth, pre.offsetHeight - pre.clientHeight],
        scroll: [pre.scrollLeft, pre.scrollTop], maximum: [pre.scrollWidth - pre.clientWidth, pre.scrollHeight - pre.clientHeight],
        focus: active === pre ? "content" : active === copy ? "copy" : active?.textContent === "Wrap" ? "wrap" : null,
        copy: copy?.getAttribute("aria-label"), actionOpacity: action ? Number(getComputedStyle(action).opacity) : null,
        copyAnnouncement: announcement?.textContent ?? null,
        border: getComputedStyle(root).borderColor, padding: [p.paddingLeft, p.paddingTop, p.paddingRight, p.paddingBottom].map(parseFloat),
        selected: String(getSelection()),
        readable: { source, title: slotText("title"), footer: slotText("footer"), viewport: pre.getAttribute("aria-label") },
      }
    })
    phases.push({ phase, state: { ...state, fonts } })
    if (screenshot) await page.screenshot({ path: path.join(artifacts, ["browser-code-block", style, mode, kind, phase].join("-") + ".png") })
  }

  await record("initial", true)
  if (kind === "plain") {
    await page.keyboard.press("Tab")
    await page.getByRole("button", { name: "Copy", exact: true }).evaluate(node => {
      if (node !== document.activeElement) throw Error("Floating action lost its authored tab order")
    })
    await page.keyboard.press("Tab")
    await record("focus", true)
    await page.keyboard.press("ArrowRight")
    await page.waitForFunction(() => document.querySelector("pre").scrollLeft > 0)
    await pre.evaluate(pre => pre.scrollLeft = pre.scrollWidth)
    await record("end-x", true)
    if (testCopy && style === "nova" && mode === "light") {
      await block.getByRole("button", { name: "Copy", exact: true }).click()
      await block.getByRole("button", { name: "Copied", exact: true }).waitFor()
      const clip = await page.evaluate(() => navigator.clipboard.readText())
      const expected = await pre.locator("code").textContent()
      if (clip.replace(/\r\n/g, "\n") !== expected) throw Error("Browser copied the wrong text (" + clip.length + " vs " + expected.length + " bytes)")
      await record("copied", true)
      await block.getByRole("button", { name: "Copy", exact: true }).waitFor()
      await record("expired")
    }
  } else if (kind === "diff") {
    await block.getByRole("button", { name: "Wrap", exact: true }).click()
    await record("wrapped", true)
  } else if (kind === "vertical") {
    await page.keyboard.press("Tab")
    await page.keyboard.press("End")
    await page.waitForFunction(() => {
      const pre = document.querySelector("pre")
      return pre.scrollTop === pre.scrollHeight - pre.clientHeight
    })
    await record("end-y", true)
    await page.keyboard.press("Home")
    await page.waitForFunction(() => document.querySelector("pre").scrollTop === 0)
    await record("home")
  } else if (kind === "sectioned") {
    await pre.evaluate(pre => {
      const range = document.createRange()
      range.selectNodeContents(pre.querySelector("code"))
      getSelection().removeAllRanges()
      getSelection().addRange(range)
    })
    await record("selected")
  }
  return phases
}
