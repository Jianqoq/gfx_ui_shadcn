import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const artifacts = path.join(repo, "artifacts")
await fs.mkdir(artifacts, { recursive: true })
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: {
    entries: ["toggle-motion.html"],
    include: [
      "react", "react/jsx-runtime", "react/jsx-dev-runtime", "react-dom/client",
      "@base-ui/react/button", "@base-ui/react/toggle", "@base-ui/react/toggle-group",
      "class-variance-authority", "clsx", "tailwind-merge",
    ],
  },
  server: { host: "127.0.0.1", port: 4296, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const cases = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const variant of ["default", "outline", "joined"]) {
      const page = await browser.newPage({ viewport: { width: 460, height: 130 }, deviceScaleFactor: 1 })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      await page.goto("http://127.0.0.1:4296/toggle-motion.html?" + new URLSearchParams({ style, mode, variant }))
      const id = name => page.getByTestId(name)
      await id("subject").waitFor()
      await page.evaluate(() => document.fonts.ready)

      await id("before").evaluate(node => {
        node.dataset.activationCount = "0"
        node.addEventListener("click", () => {
          node.dataset.activationCount = String(Number(node.dataset.activationCount) + 1)
        })
      })
      await id("before").focus()
      const buttonKeyboard = []
      const buttonCount = async () => Number(await id("before").getAttribute("data-activation-count"))
      for (const key of ["Enter", "Space"]) {
        await page.keyboard.down(key)
        buttonKeyboard.push(await buttonCount())
        await page.keyboard.down(key)
        buttonKeyboard.push(await buttonCount())
        await page.keyboard.up(key)
        buttonKeyboard.push(await buttonCount())
      }
      assert.deepEqual(buttonKeyboard, [1, 2, 2, 2, 2, 3])
      await page.keyboard.press("Tab")
      assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), "subject")
      const forward = await id("subject").evaluate(node => {
        const css = getComputedStyle(node)
        const rest = [...node.getAnimations()]
        const shadow = rest.find(animation => animation.transitionProperty === "box-shadow")
        window.activeToggleShadow = shadow
        for (const animation of rest) animation.pause()
        const length = Number(shadow.effect.getTiming().duration)
        const easing = css.transitionTimingFunction
        const samples = [0, 37.5, 75, 112.5, 150].map(time => {
          for (const animation of rest) animation.currentTime = time
          return { time, shadow: css.boxShadow }
        })
        for (const animation of rest) animation.currentTime = 37.5
        const { x, y, width, height } = node.getBoundingClientRect()
        return { length, easing, samples, bounds: [x, y, width, height] }
      })
      assert.equal(forward.length, 150)
      assert.equal(forward.easing, "cubic-bezier(0.4, 0, 0.2, 1)")

      if ((style === "nova" && mode === "light" && variant === "outline")
        || (style === "vega" && mode === "dark" && variant === "joined")) {
        await page.screenshot({ path: path.join(artifacts, `browser-toggle-motion-${style}-${mode}-${variant}-quarter.png`) })
      }

      const availabilityBatch = await id("subject").evaluate(node => {
        node.disabled = true
        node.disabled = false
        const boxShadow = getComputedStyle(node).boxShadow
        const transition = node.getAnimations().find(animation => animation.transitionProperty === "box-shadow")
        return {
          focused: node.matches(":focus-visible"),
          retained: transition === window.activeToggleShadow,
          time: Number(transition.currentTime),
          length: Number(transition.effect.getTiming().duration),
          shadow: boxShadow,
        }
      })
      assert.equal(availabilityBatch.focused, true)
      assert.equal(availabilityBatch.retained, true)
      assert.equal(availabilityBatch.time, 37.5)
      assert.equal(availabilityBatch.length, 150)
      assert.equal(availabilityBatch.shadow, forward.samples[1].shadow)

      const isPressed = async () => (await id("subject").getAttribute("aria-pressed")) === "true"
      await page.keyboard.down("Space")
      const down = await isPressed()
      await page.keyboard.up("Space")
      const up = await isPressed()
      const pressed = await id("subject").evaluate(node => {
        const css = getComputedStyle(node)
        const sample = css.boxShadow
        const transition = node.getAnimations().find(animation => animation.transitionProperty === "box-shadow")
        return {
          pressed: node.getAttribute("aria-pressed") === "true",
          retained: transition === window.activeToggleShadow,
          time: Number(transition.currentTime),
          shadow: sample,
        }
      })
      assert.equal(pressed.pressed, true)
      assert.equal(pressed.retained, true)
      assert.equal(pressed.time, 37.5)
      assert.equal(pressed.shadow, forward.samples[1].shadow)

      await page.keyboard.down("Space")
      const held = await isPressed()
      await page.keyboard.down("Space")
      const repeat = await isPressed()
      await page.keyboard.up("Space")
      const released = await isPressed()
      const space = [down, up, held, repeat, released]
      assert.deepEqual(space, variant === "joined"
        ? [true, true, false, true, true]
        : [false, true, true, true, false])
      if (!released) await page.keyboard.press("Space")

      await page.keyboard.down("Enter")
      const enterDown = await isPressed()
      await page.keyboard.down("Enter")
      const enterRepeat = await isPressed()
      await page.keyboard.up("Enter")
      const enter = [enterDown, enterRepeat, await isPressed()]
      assert.deepEqual(enter, [false, true, true])

      // Compare the reversal from the same frame that survived activation.
      await page.keyboard.press("Shift+Tab")
      assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), "before")
      const reverse = await id("subject").evaluate(node => {
        const css = getComputedStyle(node)
        const transitions = node.getAnimations()
        const shadow = transitions.find(animation => animation.transitionProperty === "box-shadow")
        const length = Number(shadow.effect.getTiming().duration)
        shadow.pause()
        return {
          length,
          samples: [0, 0.5, 1].map(fraction => {
            shadow.currentTime = fraction * length
            return { time: Number(shadow.currentTime), shadow: css.boxShadow }
          }),
        }
      })
      assert.ok(reverse.length > 35 && reverse.length < 36, JSON.stringify(reverse))

      // Retain the same focused React Toggle and enlarge it while the shadow is paused.
      let sizeChange
      if (variant !== "joined") {
        await page.keyboard.press("Tab")
        sizeChange = await id("subject").evaluate(node => {
          const css = getComputedStyle(node)
          const shadow = node.getAnimations().find(animation => animation.transitionProperty === "box-shadow")
          shadow.pause()
          shadow.currentTime = 37.5
          const initial = { height: parseFloat(css.height), shadow: css.boxShadow }
          document.querySelector('[data-testid="reconfigure"]').click()
          const height = parseFloat(css.height)
          const transitions = node.getAnimations()
          const geometry = transitions.filter(animation => animation !== shadow)
          for (const animation of geometry) animation.pause()
          const samples = [0, 37.5, 75, 150].map(time => {
            for (const animation of geometry) animation.currentTime = time
            return { time, height: parseFloat(css.height), shadow: css.boxShadow }
          })
          return {
            initial, height, samples, retained: transitions.includes(shadow),
            focused: node.matches(":focus-visible"),
            heightTransition: geometry.some(animation => animation.transitionProperty === "height"),
            shadowTime: Number(shadow.currentTime),
          }
        })
        assert.ok(sizeChange.retained && sizeChange.focused)
        assert.equal(sizeChange.shadowTime, 37.5)
        assert.equal(sizeChange.heightTransition, style === "nova")
        assert.ok(sizeChange.samples.every(sample => sample.shadow === sizeChange.initial.shadow))
      }
      assert.deepEqual(errors, [])
      cases.push({ style, mode, variant, bounds: forward.bounds, forward, availabilityBatch, pressed, space, enter, buttonKeyboard, reverse, sizeChange })
      await page.close()
    }
  }

  const sources = Object.fromEntries(await Promise.all([
    "upstream/base/button.tsx", "upstream/base/toggle.tsx", "upstream/base/toggle-group.tsx",
    "upstream/styles/nova.css", "upstream/styles/vega.css", "reference/package-lock.json",
    "reference/generate.mjs", "reference/toggle-motion.html", "reference/toggle-motion.tsx",
    "reference/capture-toggle-motion.mjs",
    "reference/node_modules/@base-ui/react/toggle/Toggle.mjs",
    "reference/node_modules/@base-ui/react/toggle-group/ToggleGroup.mjs",
  ].map(async name => [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))

  const parseLayers = cases.flatMap(entry => entry.forward.samples.map(el => el.shadow))
  assert.ok(parseLayers.some(sample => sample.includes("0.709762px")))
  await fs.writeFile(path.join(repo, "tests/fixtures/toggle-motion-browser.json"), JSON.stringify({
    browser: await browser.version(), sources, cases,
  }, null, 2) + "\n")
  console.log(cases.length + " Toggle motion scenes / " + cases.reduce((n, test) =>
    n + test.forward.samples.length + 2 + test.space.length + test.enter.length + test.buttonKeyboard.length + test.reverse.samples.length + (test.sizeChange?.samples.length ?? 0), 0) + " states")
} finally {
  await browser?.close()
  await server.close()
}
