import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-motion"),
  optimizeDeps: { entries: [path.join(root, "combobox-motion.html")] },
  server: { port: 4364, strictPort: true, hmr: { overlay: false } },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 980, height: 660 }, reducedMotion: "no-preference" })
  const profiles = []
  for (const side of ["top", "bottom", "left", "right"]) {
    await page.goto("http://127.0.0.1:4364/combobox-motion.html?side=" + side)
    await page.getByTestId("editor").waitFor()
    const phases = await page.evaluate(async () => {
      const frame = () => new Promise(requestAnimationFrame)
      const findPopup = () => document.querySelector('[data-slot="combobox-content"]')
      async function transition(open, name) {
        window.setComboboxMotionOpen(open)
        for (let nth = 0; nth < 10; nth++) {
          await frame()
          const node = findPopup()
          const animation = node?.getAnimations().find(a => a.animationName === name)
          if (animation) {
            animation.pause()
            await animation.ready
            return { node, animation }
          }
        }
        throw new Error("missing source animation " + name)
      }
      async function inspect({ node, animation }, phase, times) {
        const samples = []
        const effect = animation.effect
        const timing = effect.getTiming()
        for (const time of times) {
          animation.currentTime = time
          await frame()
          const style = getComputedStyle(node)
          samples.push({
            time,
            opacity: Number(style.opacity),
            transform: style.transform,
            origin: style.transformOrigin,
            side: node.getAttribute("data-side"),
          })
        }
        return {
          phase,
          duration: timing.duration,
          timelineEase: timing.easing,
          keyframeEasings: effect.getKeyframes().map(keyframe => keyframe.easing),
          cssEase: getComputedStyle(node).animationTimingFunction,
          animation: animation.animationName,
          expanded: document.querySelector('[data-testid="editor"]').getAttribute("aria-expanded"),
          open: node.hasAttribute("data-open"),
          closed: node.hasAttribute("data-closed"),
          ariaHidden: node.getAttribute("aria-hidden"),
          inert: node.inert,
          pointerEvents: getComputedStyle(node).pointerEvents,
          samples,
        }
      }
      const completions = window.comboboxMotionCompletions
      async function finish(animation, count) {
        animation.finish()
        for (let nth = 0; completions.length < count && nth < 10; nth++) await frame()
      }
      const enter = await transition(true, "enter")
      const opening = await inspect(enter, "opening", [0, 25, 50, 75, 99])
      const openingCompletions = [...completions]
      await finish(enter.animation, 1)
      const exit = await transition(false, "exit")
      const closing = await inspect(exit, "closing", [0, 25, 50, 75, 99])

      exit.animation.currentTime = 40
      await frame()
      const reopen = await transition(true, "enter")
      const reenter = await inspect(reopen, "reopen", [0, 25, 99])
      const kept = reopen.node === exit.node
      const reopenCompletions = [...completions]
      await finish(reopen.animation, 2)
      const final = await transition(false, "exit")
      await finish(final.animation, 3)
      for (let nth = 0; nth < 3; nth++) await frame()
      return {
        opening, closing, reenter, kept, removed: findPopup() === null,
        openingCompletions, reopenCompletions, completions: [...completions],
      }
    })
    assert.equal(phases.opening.duration, 100, side)
    assert.equal(phases.closing.duration, 100, side)
    assert.equal(phases.opening.samples[0].side, side)
    assert.equal(phases.kept, true, side)
    assert.equal(phases.removed, true, side)
    assert.deepEqual(phases.openingCompletions, [], side)
    assert.deepEqual(phases.reopenCompletions, [true], side)
    assert.deepEqual(phases.completions, [true, true, false], side)
    profiles.push({ side, ...phases })
  }
  const file = path.join(root, "../tests/fixtures/combobox-motion-browser.json")
  const data = "[\n" + profiles.map(profile => "  " + JSON.stringify(profile)).join(",\n") + "\n]\n"
  if (process.argv.includes("--write")) await fs.writeFile(file, data)
  else assert.deepEqual(profiles, JSON.parse(await fs.readFile(file, "utf8")))
  console.log("Official Combobox motion: four sides, 52 time samples, reopen and removal")

  await page.goto("http://127.0.0.1:4364/combobox-motion.html?side=bottom&multiple")
  const editor = page.getByTestId("editor")
  const completed = count => page.waitForFunction(count => window.comboboxMotionCompletions.length === count, count)
  const query = async action => ({
    action,
    editor: await editor.inputValue(),
    options: await page.locator('[data-slot="combobox-item"]').allTextContents(),
  })
  async function exit() {
    await editor.press("Escape")
    await page.evaluate(async () => {
      for (let nth = 0; nth < 10; nth++) {
        const popup = document.querySelector('[data-slot="combobox-content"]')
        const animation = popup?.getAnimations().find(animation => animation.animationName === "exit")
        if (animation) {
          animation.pause()
          await animation.ready
          return
        }
        await new Promise(requestAnimationFrame)
      }
      throw new Error("missing multiple Combobox exit")
    })
  }
  await editor.fill("Ba")
  await completed(1)
  const queryPhases = [await query("filtered")]
  await exit()
  queryPhases.push(await query("closing"))
  await editor.press("ArrowDown")
  await completed(2)
  queryPhases.push(await query("reopened-during-exit"))
  await exit()
  await page.evaluate(() => {
    const popup = document.querySelector('[data-slot="combobox-content"]')
    popup.getAnimations().find(animation => animation.animationName === "exit").finish()
  })
  await completed(3)
  await editor.press("ArrowDown")
  await completed(4)
  queryPhases.push(await query("reopened-after-exit"))

  await page.goto("http://127.0.0.1:4364/combobox-motion.html?side=bottom&multiple&portal")
  const trigger = page.getByTestId("trigger")
  await trigger.click()
  await completed(1)
  await editor.fill("Ba")
  await page.waitForFunction(() =>
    [...document.querySelectorAll('[data-slot="combobox-item"]')].map(node => node.textContent).join() === "Banana"
  )
  const portalPhases = [await query("filtered")]
  await exit()
  portalPhases.push(await query("closing"))
  await trigger.press("ArrowDown")
  await page.waitForFunction(() =>
    document.querySelector('[data-testid="trigger"]').getAttribute("aria-expanded") === "true" &&
    document.querySelector('[data-testid="editor"]')?.value === ""
  )
  portalPhases.push(await query("reopened-during-exit"))

  for (const [name, phases] of [["query", queryPhases], ["portal-query", portalPhases]]) {
    const file = path.join(root, "../tests/fixtures/combobox-motion-" + name + "-browser.json")
    if (process.argv.includes("--write")) await fs.writeFile(file, JSON.stringify(phases, null, 2) + "\n")
    else assert.deepEqual(phases, JSON.parse(await fs.readFile(file, "utf8")))
  }
  console.log("Official Combobox motion: seven external and portal multiple-selection filter states")
} finally {
  await browser?.close()
  await server.close()
}
