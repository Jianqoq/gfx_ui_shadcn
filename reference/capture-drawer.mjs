import fs from "node:fs/promises"
import path from "node:path"
import { createHash } from "node:crypto"
import "./generate.mjs"
import { createServer } from "vite"
import { chromium } from "playwright-core"

const root = import.meta.dirname, repo = path.resolve(root, "..")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"), configLoader: "native",
  cacheDir: path.join(repo, "artifacts", "drawer-vite-cache"),
  optimizeDeps: { entries: ["drawer.tsx"] },
  server: { port: 4225, strictPort: true },
})
const sizes = { down: [720, 620], up: [430, 620], left: [600, 560], right: [880, 620], trap: [720, 620], snap: [720, 620], nested: [880, 620] }
const selection = process.argv.slice(2)
const assert = (ok, message) => { if (!ok) throw Error(message) }
const screenshot = async (page, key, phase) => {
  const file = "artifacts/browser-drawer-" + key + "-" + phase + ".png"
  const bytes = await page.screenshot({ path: path.join(repo, file) })
  return { file, sha256: createHash("sha256").update(bytes).digest("hex") }
}
async function capture(page, key, phase, frame) {
  const data = await page.evaluate(async () => {
    await document.fonts.ready
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
    const map = new Map(Array.from(document.querySelectorAll("[data-testid]")).map(node => [node.dataset.testid, node]))
    for (const [prefix, popup] of [["", map.get("popup")], ["nested-", map.get("nested-popup")]]) {
      if (!popup) continue
      for (const id of ["swipe-handle", "content"]) {
        const part = popup.querySelector('[data-slot="drawer-' + id + '"]')
        if (part) map.set(prefix + id, part)
      }
    }
    const overlay = document.querySelector('[data-slot="drawer-overlay"]')
    if (overlay) map.set("overlay", overlay)
    const boxes = Object.fromEntries(Array.from(map).filter(([, node]) => node.getClientRects().length).map(([name, node]) => {
      const { x, y, width, height } = node.getBoundingClientRect()
      const css = getComputedStyle(node)
      return [name, { x, y, width, height, opacity: Number(css.opacity), slot: node.dataset.slot ?? null,
        align: css.textAlign, fontSize: css.fontSize, lineHeight: css.lineHeight, borderRadius: css.borderRadius }]
    }))
    return { boxes, focus: document.activeElement?.dataset?.testid ?? null,
      label: map.get("popup")?.getAttribute("aria-labelledby") === map.get("title")?.id,
      description: map.get("popup")?.getAttribute("aria-describedby") === map.get("description")?.id,
      expanded: map.get("trigger").getAttribute("aria-expanded") === "true",
      values: JSON.parse(map.get("values").textContent) }
  })
  return { phase, ...data, ...(frame ? { frame: await screenshot(page, key, phase) } : {}) }
}
async function drag(page, scene, amount) {
  const handle = page.locator('[data-testid="popup"] > [data-slot="drawer-swipe-handle"]')
  const { x, y, width, height } = await handle.boundingBox()
  const origin = [x + width / 2, y + height / 2]
  const delta = scene === "up" ? [0, -amount] : scene === "left" ? [-amount, 0] : scene === "right" ? [amount, 0] : [0, amount]
  await page.mouse.move(...origin)
  await page.mouse.down()
  await page.mouse.move(origin[0] + delta[0], origin[1] + delta[1], { steps: 12 })
  await page.waitForTimeout(140)
  await page.mouse.up()
}

let browser
try {
  await fs.mkdir(path.join(repo, "artifacts"), { recursive: true })
  await server.listen()
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const [scene, [width, height]] of Object.entries(sizes)) {
    const key = [style, mode, scene].join("-")
    if (selection.length && !selection.includes(key)) continue
    const page = await browser.newPage({ viewport: { width, height }, reducedMotion: "reduce" })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const url = new URL("/drawer.html", "http://127.0.0.1:4225")
    for (const [name, value] of Object.entries({ style, mode, scene })) url.searchParams.set(name, value)
    await page.goto(url.href)
    await page.waitForFunction(() => typeof window.drawerVeto === "function")
    const states = []
    const save = async (phase, frame = false) => {
      const value = await capture(page, key, phase, frame)
      states.push(value)
      return value
    }
    const initial = await save("initial")
    assert(!initial.expanded && !initial.boxes.popup, key + " initially closed")
    const trigger = page.getByTestId("trigger")
    await trigger.click()
    const open = await save("open", true)
    assert(open.expanded && open.focus === "popup" && open.label && open.description, key + " initial focus and accessible names")
    assert(Boolean(open.boxes.overlay) === !["right", "trap"].includes(scene), key + " overlay policy")
    await page.keyboard.press("Tab")
    const tab = await save("tab")
    assert(tab.focus === (scene === "nested" ? "nested-trigger" : "close"), key + " tab target " + tab.focus)
    if (scene === "snap") {
      await drag(page, scene, -175)
      const expanded = await save("snap", true)
      assert(expanded.values.snap === 0.56 && expanded.boxes.popup.y < open.boxes.popup.y, key + " snap " + JSON.stringify(expanded.values))
    } else if (scene === "nested") {
      await page.getByTestId("nested-trigger").click()
      const nested = await save("nested", true)
      assert(nested.focus === "nested-popup" && nested.boxes.content.opacity === 0, key + " nested stack")
      assert(await page.locator('[data-slot="drawer-overlay"]').count() === 1, key + " no duplicate backdrop")
      await page.keyboard.press("Escape")
      const returned = await save("nested-return")
      assert(!returned.boxes["nested-popup"] && returned.focus === "nested-trigger" && returned.boxes.content.opacity === 1, key + " nested focus return")
    } else if (scene !== "trap") {
      await drag(page, scene, 16)
      const rebound = await save("rebound")
      assert(rebound.values.open && Math.abs(rebound.boxes.popup.x - open.boxes.popup.x) < 0.02 && Math.abs(rebound.boxes.popup.y - open.boxes.popup.y) < 0.02, key + " rebound")
      if (scene === "down") {
        await page.evaluate(() => window.drawerVeto(true))
        await drag(page, scene, 140)
        const veto = await save("veto")
        assert(veto.values.open && veto.values.reasons.at(-1) === "swipe", key + " canceled swipe")
        await page.evaluate(() => window.drawerVeto(false))
      }
      await drag(page, scene, scene === "left" ? 260 : scene === "right" ? 225 : 140)
      const swiped = await save("swiped")
      assert(!swiped.values.open && !swiped.boxes.popup && swiped.values.reasons.at(-1) === "swipe", key + " swipe close")
      await trigger.click()
    }
    await page.keyboard.press("Escape")
    const escaped = await save("escape")
    assert(!escaped.boxes.popup && escaped.focus === "trigger" && escaped.values.reasons.at(-1) === "escape-key", key + " Escape focus restoration")
    await trigger.click()
    if (scene === "snap") await drag(page, scene, -350)
    await page.getByTestId("close").click()
    const closed = await save("close")
    assert(!closed.boxes.popup && closed.values.reasons.at(-1) === "close-press", key + " close part")
    if (scene === "down" || scene === "right") {
      await trigger.click()
      const outside = initial.boxes.outside
      await page.mouse.click(outside.x + outside.width / 2, outside.y + outside.height / 2)
      const dismissed = await save("outside")
      const reason = scene === "right" ? "focus-out" : "outside-press"
      assert(!dismissed.boxes.popup && dismissed.values.reasons.at(-1) === reason, key + " outside dismiss " + JSON.stringify(dismissed))
      assert(dismissed.values.actions === (scene === "right" ? 1 : 0), key + " outside activation " + JSON.stringify(dismissed))
    }
    assert(errors.length === 0, key + " " + errors.join("\n"))
    reports.push({ key, size: [width, height], states })
    console.log(key, states.length)
    await page.close()
  }
  await fs.writeFile(path.join(repo, "artifacts/browser-drawer.json"), JSON.stringify(reports, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
