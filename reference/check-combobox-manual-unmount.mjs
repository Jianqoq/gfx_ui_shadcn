import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-manual-unmount"),
  optimizeDeps: { entries: [path.join(root, "combobox-motion.html")] },
  server: { port: 4370, strictPort: true, hmr: { overlay: false } },
})

async function replay(page, portal) {
  const mode = portal ? "&portal&no-disclosure" : ""
  await page.goto("http://127.0.0.1:4370/combobox-motion.html?side=bottom&multiple&manual" + mode)
  await page.waitForFunction(() => typeof window.unmountComboboxMotion === "function")
  const editor = page.getByTestId("editor")
  const trigger = portal ? page.getByTestId("trigger") : editor
  const capture = action => page.evaluate(async action => {
    await new Promise(requestAnimationFrame)
    await new Promise(requestAnimationFrame)
    const surface = document.querySelector('[data-slot="combobox-content"]')
    const editor = document.querySelector('[data-testid="editor"]')
    const focus = document.activeElement?.getAttribute("data-testid")
    const opener = document.querySelector('[data-testid="trigger"]') ?? editor
    return {
      action,
      mounted: surface !== null,
      same: surface !== null && surface === window.firstManualPopup,
      sameAsFresh: surface !== null && surface === window.freshManualPopup,
      expanded: opener?.getAttribute("aria-expanded") === "true",
      focus,
      editor: editor?.value ?? null,
      options: [...document.querySelectorAll('[data-slot="combobox-item"]')].map(node => node.textContent),
      opacity: surface ? Number(getComputedStyle(surface).opacity) : null,
      completions: [...window.comboboxMotionCompletions],
    }
  }, action)
  const unmount = () => page.evaluate(() => window.unmountComboboxMotion())
  const completeOpenCount = count => page.waitForFunction(count => {
    return window.comboboxMotionCompletions.filter(Boolean).length >= count
  }, count, { timeout: 5000 })
  const closeAndFindTrack = () => page.evaluate(async () => {
    const frame = () => new Promise(requestAnimationFrame)
    for (let attempt = 0; attempt < 12; attempt++) {
      const node = document.querySelector('[data-slot="combobox-content"]')
      const track = node?.getAnimations().find(animation => animation.animationName === "exit")
      if (track) {
        track.pause()
        await track.ready
        track.currentTime = 40
        window.manualExit = track
        return
      }
      await frame()
    }
    throw new Error("missing retained exit timeline")
  })
  const frames = []
  await unmount()
  frames.push(await capture("unmount-before-opening"))
  if (portal) await trigger.click()
  await editor.fill("Ba")
  await completeOpenCount(1)
  await page.evaluate(() => {
    window.firstManualPopup = document.querySelector('[data-slot="combobox-content"]')
  })
  frames.push(await capture("filtered"))
  await page.keyboard.press("Escape")
  await closeAndFindTrack()
  frames.push(await capture("exiting"))
  await page.evaluate(() => window.manualExit.finish())
  frames.push(await capture("held-after-motion"))
  await page.keyboard.press("ArrowDown")
  await completeOpenCount(2)
  frames.push(await capture("reopened-without-unmount"))
  await page.keyboard.press("Escape")
  await closeAndFindTrack()
  await unmount()
  await page.locator('[data-slot="combobox-content"]').waitFor({ state: "detached" })
  frames.push(await capture("unmount-mid-animation"))
  await unmount()
  frames.push(await capture("unmount-again"))
  await trigger.press("ArrowDown")
  await completeOpenCount(3)
  await editor.fill("Ba")
  await page.evaluate(() => {
    window.freshManualPopup = document.querySelector('[data-slot="combobox-content"]')
  })
  frames.push(await capture("fresh-open"))
  await unmount()
  frames.push(await capture("unmount-while-open"))
  return frames
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 980, height: 660 }, reducedMotion: "no-preference" })
  const cases = []
  for (const portal of [false, true]) {
    cases.push({ mode: portal ? "portal" : "external", frames: await replay(page, portal) })
  }
  const file = path.join(root, "../tests/fixtures/combobox-manual-unmount-browser.json")
  if (process.argv.includes("--write")) await fs.writeFile(file, JSON.stringify(cases, null, 2) + "\n")
  else assert.deepEqual(cases, JSON.parse(await fs.readFile(file, "utf8")))
  console.log("Official Combobox manual unmount: 18 lifecycle states across both editor locations")
} finally {
  await browser?.close()
  await server.close()
}
