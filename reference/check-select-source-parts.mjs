import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "select-source-parts.html"
const server = await createServer({
  root,
  configLoader: "runner",
  cacheDir: path.join(root, "../artifacts/.vite-select-source-parts"),
  optimizeDeps: { entries: [entry], include: ["@base-ui/react/select"] },
  server: { host: "127.0.0.1", port: 4315, strictPort: true, watch: null, ws: false },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 1040, height: 900 } })
  const slot = suffix => page.locator(`[data-slot=select-${suffix}]`)
  const attribute = async (node, name, value) =>
    assert.equal(await node.getAttribute(`data-${name}`), value, name)
  const frames = () => page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
  const publishPopupOpen = open => page.evaluate(open => {
    document.dispatchEvent(new CustomEvent("select-fixture-open", { detail: open }))
    const popup = document.querySelector("[data-slot=select-content]")
    return ["open", "closed", "starting-style", "ending-style"].filter(a => popup?.hasAttribute(`data-${a}`))
  }, open)
  const placeTrigger = (mode, name, y, x = 120) => page.getByTestId(`${mode}-${name}-case`).evaluate((node, { x, y }) => {
    document.documentElement.style.overflow = "hidden"
    Object.assign(node.style, { position: "absolute", left: `${x}px`, top: `${y - 24}px` })
  }, { x, y })

  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const show = async (name, props = {}) => {
      const params = new URLSearchParams({ style, mode, case: name, focus: "true", ...props })
      await page.goto(`http://127.0.0.1:4315/${entry}?${params}`)
      await slot("trigger").waitFor()
    }
    await show("small", { align: "false" })
    await attribute(slot("trigger"), "size", "sm")
    await attribute(slot("trigger"), "placeholder", "")
    await attribute(slot("value"), "placeholder", "")
    assert.equal(await slot("trigger").locator(":scope > [data-slot=select-value]").count(), 1)
    await slot("trigger").focus()
    await slot("content").waitFor({ state: "attached" })
    await attribute(slot("content"), "closed", "")
    await slot("trigger").press("ArrowDown")
    await slot("content").waitFor()
    await attribute(slot("trigger"), "popup-open", "")
    await attribute(slot("trigger"), "pressed", "")
    await attribute(slot("content"), "open", "")
    await attribute(slot("content"), "align-trigger", "false")
    assert.equal(await slot("content").locator('[role=listbox] > [data-slot=select-group]').count(), 1)
    await attribute(slot("group").locator(":scope > [data-slot=select-label]"), "slot", "select-label")
    await attribute(slot("group").locator(":scope > [data-slot=select-separator]"), "orientation", "horizontal")
    assert.ok(await slot("group").locator(":scope > [data-slot=select-item]").count() > 1)
    assert.equal(await slot("scroll-up-button").count(), 0)
    assert.equal(await slot("scroll-down-button").count(), 0)
    await page.getByTestId(`${mode}-small-apple`).press("Enter")
    await page.waitForFunction(() => !document.querySelector("[data-slot=select-trigger]")?.hasAttribute("data-placeholder"))
    await slot("content").waitFor({ state: "hidden" })
    await attribute(slot("trigger"), "placeholder", null)
    await attribute(slot("value"), "placeholder", null)
    await attribute(slot("trigger"), "popup-open", null)
    await attribute(slot("content"), "closed", "")

    await show("selected", { align: "false", "position-align": "end", "align-offset": "48" })
    await placeTrigger(mode, "selected", 140)
    await slot("trigger").focus()
    await slot("content").waitFor({ state: "attached" })
    await attribute(slot("content"), "side", "bottom")
    await attribute(slot("content"), "align", "end")
    await page.keyboard.press("ArrowDown")
    await page.locator('[data-slot=select-content][data-open][data-side=bottom][data-align=end]').waitFor()
    await placeTrigger(mode, "selected", 850)
    await page.locator('[data-slot=select-content][data-open][data-side=top][data-align=end]').waitFor()
    await placeTrigger(mode, "selected", 850, 20)
    await page.locator('[data-slot=select-content][data-open][data-side=top][data-align=start]').waitFor()
    await page.keyboard.press("Escape")
    await slot("content").waitFor({ state: "hidden" })
    await attribute(slot("content"), "side", "top")
    await attribute(slot("content"), "align", "start")

    await show("scroll", { value: "option-25" })
    await page.evaluate(() => {
      const selector = "[data-slot=select-scroll-up-button],[data-slot=select-scroll-down-button]"
      const recordStart = element => {
        if (element.matches(selector) && element.hasAttribute("data-starting-style")) {
          document.body.setAttribute(`data-arrow-start-${element.getAttribute("data-direction")}`, "")
        }
      }
      new MutationObserver(records => {
        for (const record of records) {
          for (const node of record.addedNodes) {
            if (!(node instanceof Element)) continue
            recordStart(node)
            node.querySelectorAll(selector).forEach(recordStart)
          }
        }
      }).observe(document.body, { childList: true, subtree: true })
    })
    await slot("trigger").press("ArrowDown")
    await slot("content").waitFor()
    await attribute(slot("trigger"), "size", "default")
    await attribute(slot("content"), "align-trigger", "true")
    await attribute(slot("content"), "side", "none")
    await attribute(slot("content"), "align", "center")
    for (const direction of ["up", "down"]) {
      const arrow = slot("content").locator(`:scope > [data-slot=select-scroll-${direction}-button]`)
      await arrow.waitFor()
      await attribute(arrow, "direction", direction)
      await attribute(arrow, "visible", "")
      await attribute(page.locator("body"), `arrow-start-${direction}`, "")
    }
    const up = slot("scroll-up-button")
    const retainedUp = await up.elementHandle()
    const list = slot("content").getByRole("listbox")
    const scrollOffset = await list.evaluate(element => element.scrollTop)
    const changeScroll = offset => list.evaluate((element, offset) => {
      element.scrollTop = offset
      element.dispatchEvent(new Event("scroll"))
    }, offset)
    const holdExit = await page.addStyleTag({ content: `
      @keyframes select-fixture-hold-arrow { to { opacity: .2 } }
      [data-slot=select-scroll-up-button][data-ending-style]:not([data-visible]) {
        animation: select-fixture-hold-arrow 100s linear both !important;
      }
    ` })
    await changeScroll(0)
    const endingUp = up.and(page.locator("[data-ending-style]:not([data-visible])"))
    await endingUp.waitFor({ state: "attached" })
    await changeScroll(scrollOffset)
    await up.and(page.locator("[data-visible]:not([data-starting-style]):not([data-ending-style])")).waitFor({ state: "attached" })
    assert.ok(await retainedUp.evaluate(node => node === document.querySelector("[data-slot=select-scroll-up-button]")))
    await retainedUp.dispose()
    await holdExit.evaluate(node => node.remove())
    await changeScroll(0)
    await up.waitFor({ state: "detached" })
    await page.keyboard.press("Escape")
    await slot("content").waitFor({ state: "hidden" })
    await attribute(slot("content"), "side", "bottom")

    await show("selected", { "position-align": "end" })
    await placeTrigger(mode, "selected", 8)
    await slot("trigger").focus()
    await page.keyboard.press("ArrowDown")
    await page.locator('[data-slot=select-content][data-open][data-side=bottom][data-align=end]').waitFor()
    await attribute(slot("content"), "align-trigger", "true")

    await show("disabled")
    await attribute(slot("trigger"), "disabled", "")
    await show("readonly")
    await frames()
    await attribute(slot("trigger"), "readonly", "")

    await show("selected", { "popup-phases": "" })
    await slot("trigger").focus()
    await slot("content").waitFor({ state: "attached" })
    await page.addStyleTag({ content: `
      @keyframes select-fixture-hold-exit { to { opacity: .2 } }
      [data-slot=select-content][data-closed][data-ending-style] {
        animation: select-fixture-hold-exit 100s linear both !important;
      }
    ` })
    const restingOpen = page.locator("[data-slot=select-content][data-open]:not([data-starting-style]):not([data-ending-style])")
    assert.deepEqual(await publishPopupOpen(true), ["open", "starting-style"])
    await restingOpen.waitFor()
    assert.deepEqual(await publishPopupOpen(false), ["closed", "ending-style"])
    assert.deepEqual(await publishPopupOpen(true), ["open", "ending-style"])
    await restingOpen.waitFor()
    assert.deepEqual(await publishPopupOpen(false), ["closed", "ending-style"])
    await slot("content").evaluate(popup => popup.getAnimations().forEach(animation => animation.finish()))
    await page.locator("[data-slot=select-content][data-closed]:not([data-ending-style])").waitFor({ state: "attached" })
    assert.deepEqual(await publishPopupOpen(true), ["open", "starting-style"])

    await show("selected", { "popup-phases": "", "initial-open": "true", align: "true" })
    await restingOpen.waitFor()
    assert.deepEqual(JSON.parse(await page.getByTestId("initial-popup-phase").textContent()), ["open"])
    assert.deepEqual(await publishPopupOpen(false), ["closed", "ending-style"])
    await page.waitForFunction(() => !document.querySelector("[data-slot=select-content][data-ending-style]"))
  }
  console.log(`Nine Select parts and live attributes verified in four Chromium ${await browser.version()} scenes`)
} finally {
  await browser?.close()
  await server.close()
}
