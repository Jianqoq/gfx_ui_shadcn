import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const output = path.join(root, "../artifacts")
const port = 4198
// Keep the OTP dependency separate so earlier browser captures retain their exact input lockfile.
const entry = path.join(root, "input-otp-deps/node_modules/input-otp/dist/index.mjs")
await fs.access(entry).catch(() => {
  throw Error("Run npm ci --prefix reference/input-otp-deps --legacy-peer-deps before capturing Input OTP")
})
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["input-otp.html"] },
  resolve: { alias: { "input-otp": entry } },
  server: { port, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  await fs.mkdir(output, { recursive: true })
  const reports = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const page = await browser.newPage({ viewport: { width: 600, height: 240 } })
      const errors = []
      page.on("pageerror", (error) => errors.push(error.message))
      await page.context().grantPermissions(["clipboard-read", "clipboard-write"])
      await page.goto("http://127.0.0.1:" + port + "/input-otp.html?style=" + style + "&mode=" + mode)
      await page.waitForFunction(() => window.otpFixture)
      await page.evaluate(() => document.fonts.ready)
      const slots = page.locator('[data-slot="input-otp-slot"]')
      const phases = []
      const command = (name, value) => page.evaluate(([name, value]) => window.otpFixture[name](value), [name, value])
      const paste = async (text) => {
        await page.evaluate((value) => navigator.clipboard.writeText(value), text)
        await page.keyboard.press("Control+v")
      }
      const record = async (phase, capture = false) => {
        await page.evaluate(async () => {
          for (let i = 0; i < 4; i++) await new Promise((resolve) => requestAnimationFrame(resolve))
        })
        if (capture) await page.waitForTimeout(165)
        const state = await page.evaluate((paint) => {
          const input = document.querySelector('[data-slot="input-otp"]')
          const container = input.closest("[data-input-otp-container]")
          const slots = [...container.querySelectorAll('[data-slot="input-otp-slot"]')]
          const caret = container.querySelector(".animate-caret-blink")
          const timeline = caret?.getAnimations()[0]
          if (paint && timeline) {
            timeline.pause()
            timeline.currentTime = 0
          }
          const box = (element) => {
            const { x, y, width, height } = element.getBoundingClientRect()
            const style = getComputedStyle(element)
            return {
              x, y, width, height, background: style.backgroundColor, shadow: style.boxShadow,
              border: style.borderRightColor, leftWidth: style.borderLeftWidth, radius: style.borderRadius,
            }
          }
          const focused = input === document.activeElement
          return {
            value: input.value,
            placeholder: input.getAttribute("aria-placeholder"),
            selection: focused ? [input.selectionStart, input.selectionEnd, input.selectionDirection] : null,
            slots: slots.map((slot) => slot.textContent),
            active: slots.flatMap((slot, index) => slot.dataset.active === "true" ? [index] : []),
            caret: caret ? slots.indexOf(caret.closest('[data-slot="input-otp-slot"]')) : null,
            changes: [...window.otpFixture.changes],
            completions: [...window.otpFixture.completions],
            submissions: [...window.otpFixture.submissions],
            submitted: new FormData(input.form).get("otp"),
            valid: input.validity.valid,
            disabled: input.disabled,
            readOnly: input.readOnly,
            paint: paint ? {
              container: box(container),
              opacity: getComputedStyle(container).opacity,
              slots: slots.map(box),
              groups: [...container.querySelectorAll('[data-slot="input-otp-group"]')].map(box),
              separator: box(container.querySelector('[data-slot="input-otp-separator"]')),
              input: { ...box(input), letterSpacing: getComputedStyle(input).letterSpacing, font: getComputedStyle(input).font },
              caret: caret ? box(caret) : null,
              caretFrames: timeline?.effect.getKeyframes(),
            } : undefined,
          }
        }, capture)
        phases.push({ phase, ...state })
        if (capture) await page.screenshot({ path: path.join(output, ["browser", "input-otp", style, mode, phase].join("-") + ".png") })
      }
      await record("empty", true)
      await page.keyboard.press("Tab")
      await record("focus", true)
      await page.keyboard.type("12", { delay: 35 })
      await record("partial", true)
      await page.keyboard.press("x")
      await record("reject-character")
      await page.keyboard.type("3456", { delay: 35 })
      await record("complete", true)
      await page.keyboard.press("ArrowLeft")
      await record("left")
      await page.keyboard.press("Shift+ArrowLeft")
      await record("shift-left")
      await page.keyboard.press("Backspace")
      await record("delete-selection")
      await page.keyboard.press("Control+a")
      await paste("987654321")
      await record("paste-limited")
      await page.keyboard.press("Home")
      await paste("Z")
      await record("reject-paste")
      await command("setTransform", true)
      await paste("12-34")
      await record("paste-transformed")
      await paste("1")
      await record("paste-same-value")
      await page.keyboard.press("Home")
      await paste("5\n6")
      await record("paste-newline")
      await page.locator("#outside").click()
      await record("blur")
      await page.mouse.click((await slots.nth(1).boundingBox()).x + 16, 40)
      await record("click-second-slot")
      await page.mouse.click(25, 40)
      await record("click-left-edge")
      await page.mouse.click(36, 40)
      await record("click-near-start")
      await page.mouse.click(50, 40)
      await record("click-past-text")
      await page.mouse.move(25, 40)
      await page.mouse.down()
      await page.mouse.move(60, 40, { steps: 6 })
      await page.mouse.up()
      await record("drag-selection")
      await command("setValue", "70")
      await record("external-partial")
      await command("setValue", "701234")
      await record("external-complete")
      await page.keyboard.press("Enter")
      await command("setInvalid", true)
      await record("invalid", true)
      await command("setReadOnly", true)
      await page.keyboard.press("Backspace")
      await record("read-only")
      await command("setDisabled", true)
      await record("disabled", true)
      const cdp = await page.context().newCDPSession(page)
      await cdp.send("DOM.enable")
      await cdp.send("CSS.enable")
      const document = await cdp.send("DOM.getDocument")
      const { nodeId } = await cdp.send("DOM.querySelector", {
        nodeId: document.root.nodeId,
        selector: '[data-slot="input-otp"]',
      })
      const { fonts } = await cdp.send("CSS.getPlatformFontsForNode", { nodeId })
      await cdp.detach()
      const pointerMetrics = await page.evaluate(() => {
        const input = document.querySelector('[data-slot="input-otp"]')
        const style = getComputedStyle(input)
        const ctx = document.createElement("canvas").getContext("2d")
        ctx.font = style.fontSize + " " + style.fontFamily
        ctx.letterSpacing = style.letterSpacing
        return { font: ctx.font, advance: ctx.measureText("0").width, letterSpacing: ctx.letterSpacing }
      })
      if (errors.length) throw Error(errors.join("\n"))
      reports.push({ style, mode, phases, fonts, pointerMetrics })
      await page.close()
      console.log(style + "/" + mode + ": " + phases.length + " browser states")
    }
  }
  await fs.writeFile(path.join(output, "browser-input-otp.json"), JSON.stringify({ browser: browser.version(), reports }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
