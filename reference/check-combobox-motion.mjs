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
      const enter = await transition(true, "enter")
      const opening = await inspect(enter, "opening", [0, 25, 50, 75, 99])
      enter.animation.finish()
      await frame()
      const exit = await transition(false, "exit")
      const closing = await inspect(exit, "closing", [0, 25, 50, 75, 99])

      exit.animation.currentTime = 40
      await frame()
      const reopen = await transition(true, "enter")
      const reenter = await inspect(reopen, "reopen", [0, 25, 99])
      const kept = reopen.node === exit.node
      reopen.animation.finish()
      await frame()
      const final = await transition(false, "exit")
      final.animation.finish()
      for (let nth = 0; nth < 3; nth++) await frame()
      return { opening, closing, reenter, kept, removed: findPopup() === null }
    })
    assert.equal(phases.opening.duration, 100, side)
    assert.equal(phases.closing.duration, 100, side)
    assert.equal(phases.opening.samples[0].side, side)
    assert.equal(phases.kept, true, side)
    assert.equal(phases.removed, true, side)
    profiles.push({ side, ...phases })
  }
  const file = path.join(root, "../tests/fixtures/combobox-motion-browser.json")
  const data = "[\n" + profiles.map(profile => "  " + JSON.stringify(profile)).join(",\n") + "\n]\n"
  if (process.argv.includes("--write")) await fs.writeFile(file, data)
  else assert.deepEqual(profiles, JSON.parse(await fs.readFile(file, "utf8")))
  console.log("Official Combobox motion: four sides, 52 time samples, reopen and removal")
} finally {
  await browser?.close()
  await server.close()
}
