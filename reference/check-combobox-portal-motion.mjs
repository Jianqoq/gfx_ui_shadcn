import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-combobox-portal-motion"),
  optimizeDeps: { entries: [path.join(root, "combobox-motion.html")] },
  server: { port: 4366, strictPort: true, hmr: { overlay: false } },
})

async function sample(page, profile) {
  const url = "http://127.0.0.1:4366/combobox-motion.html?side=bottom&multiple&portal&"
  await page.goto(url + profile)
  const trigger = page.getByTestId("trigger")
  const editor = page.getByTestId("editor")
  const complete = count => page.waitForFunction(
    count => window.comboboxMotionCompletions.length === count, count, { timeout: 5000 },
  )
  const snapshot = action => page.evaluate(action => {
    const surface = document.querySelector('[data-slot="combobox-content"]')
    const trigger = document.querySelector('[data-testid="trigger"]')
    const bounds = surface?.parentElement.getBoundingClientRect()
    return {
      action,
      editor: document.querySelector('[data-testid="editor"]')?.value ?? null,
      focus: document.activeElement?.getAttribute("data-testid"),
      options: [...document.querySelectorAll('[data-slot="combobox-item"]')].map(node => node.textContent),
      expanded: trigger.getAttribute("aria-expanded") === "true",
      mounted: surface !== null,
      same: surface !== null && surface === window.initialPortal,
      side: surface?.getAttribute("data-side") ?? null,
      gap: bounds ? Math.round(bounds.top - trigger.getBoundingClientRect().bottom) : null,
      completions: [...window.comboboxMotionCompletions],
    }
  }, action)

  await trigger.click()
  await complete(1)
  await page.evaluate(() => { window.initialPortal = document.querySelector('[data-slot="combobox-content"]') })
  await editor.fill("Ba")
  await page.waitForFunction(() =>
    [...document.querySelectorAll('[data-slot="combobox-item"]')].map(node => node.textContent).join() === "Banana"
  )
  const frames = [await snapshot("filtered")]
  await editor.press("Escape")
  await page.evaluate(async () => {
    for (let frame = 0; frame < 10; frame++) {
      const popup = document.querySelector('[data-slot="combobox-content"]')
      const exit = popup?.getAnimations().find(animation => animation.animationName === "exit")
      if (exit) {
        exit.pause()
        await exit.ready
        exit.currentTime = 40
        return
      }
      await new Promise(requestAnimationFrame)
    }
    throw new Error("missing portal exit timeline")
  })
  frames.push(await snapshot("exiting"))
  await page.keyboard.press("ArrowDown")
  await complete(2)
  frames.push(await snapshot("reopened"))
  await editor.press("Escape")
  await complete(3)
  await page.locator('[data-slot="combobox-content"]').waitFor({ state: "detached" })
  frames.push(await snapshot("unmounted"))
  assert.deepEqual(frames.map(frame => frame.same), [true, true, true, false], profile)
  assert.deepEqual(frames.map(frame => frame.completions), [[true], [true], [true, true], [true, true, false]], profile)
  return frames
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 980, height: 660 }, reducedMotion: "no-preference" })
  const profiles = []
  for (const profile of ["no-disclosure", "explicit-anchor"]) {
    profiles.push({ profile, frames: await sample(page, profile) })
  }
  const fixture = path.join(root, "../tests/fixtures/combobox-portal-motion-browser.json")
  if (process.argv.includes("--write")) {
    await fs.writeFile(fixture, JSON.stringify(profiles, null, 2) + "\n")
  } else {
    assert.deepEqual(profiles, JSON.parse(await fs.readFile(fixture, "utf8")))
  }
  console.log("Official Combobox portal motion: eight lifecycle, geometry and completion states")
} finally {
  await browser?.close()
  await server.close()
}
