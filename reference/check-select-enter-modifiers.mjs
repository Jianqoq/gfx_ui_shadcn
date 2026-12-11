import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const triggerScene = "select-trigger-availability.html"
const optionScene = "select-item-content.html"
const server = await createServer({
  root,
  configLoader: "runner",
  cacheDir: path.resolve(root, "../artifacts/.vite-select-enter"),
  optimizeDeps: { entries: [triggerScene, optionScene], include: ["@base-ui/react/select"] },
  server: { host: "127.0.0.1", port: 4313, strictPort: true, watch: null, ws: false },
})

const chords = [
  [], ["Shift"], ["Control"], ["Alt"], ["Meta"],
  ["Control", "Shift"], ["Alt", "Shift"], ["Meta", "Shift"],
]

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 500, height: 410 } })
  const frames = () => page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
  let count = 0
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    for (const native of [true, false]) for (const option of [true, false]) {
      const params = new URLSearchParams({ style, mode })
      if (native) params.set("native", "")
      if (!option) params.set("space", "") // Enables the trigger in this fixture.
      const scene = option ? optionScene : triggerScene
      const trigger = page.getByTestId(option ? "trigger" : "subject")
      const target = option ? page.getByTestId("green") : trigger
      for (const modifiers of chords) {
        await page.goto(`http://127.0.0.1:4313/${scene}?${params}`)
        if (option) await trigger.press("ArrowDown")
        await target.focus()
        const defaultActivates = !native || modifiers.every(key => key === "Shift")
        const expectedOpen = option ? !defaultActivates : defaultActivates
        const label = `${style}/${mode}/${option ? "option" : "trigger"}/native=${native}/${[...modifiers, "Enter"].join("+")}`
        const check = async () => {
          assert.equal(await trigger.getAttribute("aria-expanded"), String(expectedOpen), label)
          if (option) assert.ok((await trigger.textContent()).includes(defaultActivates ? "Green Apple" : "Banana"), label)
          if (!defaultActivates) assert.ok(await target.evaluate(node => document.activeElement === node), label)
        }
        for (const key of modifiers) await page.keyboard.down(key)
        await page.keyboard.down("Enter")
        await frames()
        await check()
        await page.keyboard.up("Enter")
        for (const key of [...modifiers].reverse()) await page.keyboard.up(key)
        await frames()
        await check()
        count++
      }
    }
  }
  console.log(`${count} official Select Enter modifier cases on Chromium ${await browser.version()}`)
} finally {
  await browser?.close()
  await server.close()
}
