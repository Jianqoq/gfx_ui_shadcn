import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const entry = "select-source-parts.html"
const server = await createServer({
  root: import.meta.dirname,
  configLoader: "runner",
  cacheDir: path.join(import.meta.dirname, "../artifacts/.vite-select-source-parts"),
  optimizeDeps: { entries: [entry], include: ["@base-ui/react/select"] },
  server: { host: "127.0.0.1", port: 4316, strictPort: true, watch: null, ws: false },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ hasTouch: true, viewport: { width: 1040, height: 520 },
      reducedMotion: mode === "dark" ? "reduce" : "no-preference" })
    const session = await page.context().newCDPSession(page)
    const touch = (type, x, y) => session.send("Input.dispatchTouchEvent", {
      type, touchPoints: type === "touchEnd" ? [] : [{ x, y }],
    })
    const settle = () => page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    const trigger = page.locator('[data-slot="select-trigger"]')
    const popup = page.locator('[data-slot="select-content"]')
    const read = () => page.evaluate(() => {
      const trigger = document.querySelector('[data-slot="select-trigger"]')
      const popup = document.querySelector('[data-slot="select-content"]')
      return {
        open: trigger.getAttribute("aria-expanded") === "true",
        value: trigger.querySelector('[data-slot="select-value"]').textContent,
        side: popup?.dataset.side,
        align: popup?.dataset.alignTrigger,
        offset: popup?.scrollTop,
        arrows: document.querySelectorAll('[data-slot^="select-scroll-"]').length,
      }
    })
    const startFling = async () => {
      const initial = await read()
      const box = await popup.boundingBox()
      const x = Math.round(box.x + box.width / 2)
      const y = Math.round(box.y + box.height * 0.8)
      const travel = 120
      await touch("touchStart", x, y)
      for (let i = 1; i <= 5; i++) await touch("touchMove", x, y - travel * i / 5)
      await touch("touchEnd")
      await page.waitForFunction(minimum => document.querySelector('[data-slot="select-content"]').scrollTop > minimum,
        initial.offset + travel + 24, { timeout: 1500 })
      return { box, x, y, initial }
    }
    const params = new URLSearchParams({ style, mode, case: "scroll", value: "option-25" })
    await page.goto(`http://127.0.0.1:4316/${entry}?${params}`)
    await page.getByTestId(`${mode}-scroll-case`).evaluate(node => {
      document.documentElement.style.overflow = "hidden"
      Object.assign(node.style, { position: "absolute", left: "120px", top: "76px" })
    })
    const anchor = await trigger.boundingBox()
    await touch("touchStart", Math.round(anchor.x + anchor.width / 2), Math.round(anchor.y + anchor.height / 2))
    await settle()
    assert.equal((await read()).open, false)
    await touch("touchEnd")
    await popup.waitFor()
    await settle()
    const opened = await read()
    const { offset, ...placement } = opened
    assert.deepEqual(placement, { open: true, value: "Option 25", side: "bottom", align: "true", arrows: 0 })
    assert.ok(offset > 0, "touch still reveals the initial selection")

    const box = await popup.boundingBox()
    const x = Math.round(box.x + box.width / 2)
    const y = Math.round(box.y + box.height * 0.75)
    await touch("touchStart", x, y)
    for (let i = 1; i <= 8; i++) await touch("touchMove", x, y - 17 * i)
    await new Promise(resolve => setTimeout(resolve, 150))
    await touch("touchEnd")
    await settle()
    const moved = await read()
    assert.ok(moved.open && moved.value === opened.value && moved.offset > opened.offset)

    await page.setViewportSize({ width: 1050, height: 520 })
    await settle()
    assert.deepEqual(await read(), moved, "anchored touch popup remains open after resize")
    const item = await page.evaluate(({ x, y }) => document.elementFromPoint(x, y)?.closest('[role="option"]')?.textContent, { x, y })
    assert.ok(item && item !== opened.value)
    await touch("touchStart", x, y)
    await settle()
    assert.equal((await read()).value, opened.value)
    await touch("touchEnd")
    await popup.waitFor({ state: "hidden" })
    assert.equal((await read()).value, item)

    await trigger.click()
    await popup.waitFor()
    await settle()
    const mouse = await read()
    assert.ok(mouse.open && mouse.side === "none" && mouse.arrows > 0)

    await page.keyboard.press("Escape")
    await popup.waitFor({ state: "hidden" })
    await trigger.tap()
    await popup.waitFor()
    await settle()
    const { box: flingBox, x: flingX, y: flingY, initial: flingStart } = await startFling()
    const brakeX = style === "vega" && mode === "dark" ? Math.round(flingBox.x + flingBox.width + 40) : flingX
    await touch("touchStart", brakeX, flingY)
    await touch("touchEnd")
    await settle()
    const stopped = await read()
    assert.ok(stopped.open && stopped.value === flingStart.value)
    await new Promise(resolve => setTimeout(resolve, 180))
    assert.deepEqual(await read(), stopped, "the first tap brakes the fling without selecting")
    const stoppedItem = await page.evaluate(({ x, y }) => document.elementFromPoint(x, y)?.closest('[role="option"]')?.textContent,
      { x: flingX, y: flingY })
    assert.ok(stoppedItem && stoppedItem !== stopped.value)
    await touch("touchStart", flingX, flingY)
    await touch("touchEnd")
    await popup.waitFor({ state: "hidden" })
    assert.equal((await read()).value, stoppedItem, "the second tap selects the stopped row")

    if (style === "nova" && mode === "light") {
      await trigger.tap()
      await popup.waitFor()
      await settle()
      const { x, y } = await startFling()
      const moving = await read()
      await page.mouse.move(x, y)
      await page.mouse.wheel(0, -180)
      await page.waitForFunction(minimum => document.querySelector('[data-slot="select-content"]').scrollTop > minimum,
        moving.offset + 24, { timeout: 1500 })
      await page.keyboard.press("ArrowDown")
      await settle()
      const keyboardStop = await read()
      await new Promise(resolve => setTimeout(resolve, 180))
      assert.deepEqual(await read(), keyboardStop, "keyboard navigation brakes the fling")
    }
    console.log(`${style}/${mode} Chromium ${browser.version()}: pan +${moved.offset - opened.offset}px, fling stopped at +${stopped.offset - flingStart.offset}px`)
    await page.context().close()
  }
} finally {
  await browser?.close()
  await server.close()
}
