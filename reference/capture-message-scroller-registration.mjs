import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const port = 4271
const server = await createServer({ root, configFile: path.join(root, "message-scroller.vite.config.mjs"),
  cacheDir: path.join(repo, "artifacts", ".vite-message-scroller-registration"),
  optimizeDeps: { entries: ["message-scroller-registration.html"] },
  server: { port, strictPort: true } })
let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const page = await browser.newPage({ viewport: { width: 520, height: 320 } })
  const url = `http://127.0.0.1:${port}/message-scroller-registration.html`
  const read = async phase => page.evaluate(async phase => {
    for (let frame = 0; frame < 5; frame++) {
      await new Promise(resolve => requestAnimationFrame(resolve))
    }
    const viewport = document.querySelector('[data-testid="viewport"]')
    return { phase, position: viewport.scrollTop, ...window.visibility }
  }, phase)
  await page.goto(url)
  await page.waitForFunction(() => Boolean(window.commands))
  const states = []
  for (const phase of ["default", "end", "start", "id-jump"]) {
    await page.evaluate(phase => {
      if (phase === "end") window.commands.scrollToEnd({ behavior: "instant" })
      if (phase === "start") window.commands.scrollToStart({ behavior: "instant" })
      if (phase === "id-jump") window.commands.scrollToMessage("shared", { behavior: "instant", align: "start" })
    }, phase)
    states.push(await read(phase))
  }
  assert(states[0].position === 0 && states[1].position > 0)
  assert(states[3].position > states[1].position, "the registered last row can align at the top")

  await page.goto(url + "?live")
  await page.waitForFunction(() => Boolean(window.commands))
  const live = [await read("initial")]
  const scroll = async (phase, top, sequence = live) => {
    await page.getByTestId("viewport").evaluate((viewport, top) => { viewport.scrollTop = top }, top)
    sequence.push({ scrollTo: top, ...await read(phase) })
  }
  await page.evaluate(() => window.setExtra(true))
  live.push(await read("register"))
  await scroll("partial", 20)
  await scroll("past", 57)
  await scroll("edge", 56)
  await scroll("end", 228)
  await scroll("both-change", 0)
  await scroll("minor", 1)
  await page.evaluate(() => window.setExtra(false))
  live.push(await read("remove"))
  await scroll("stable", 2)
  await scroll("half", 28)
  await scroll("below-half", 29)
  await scroll("touch", 56)
  await page.evaluate(() => window.setExtra(true))
  live.push(await read("rejoin"))
  await scroll("over-one-percent", 55)
  await page.evaluate(() => window.setWatching(false))
  await read("disconnected")
  await page.evaluate(() => window.setWatching(true))
  live.push(await read("resubscribe"))
  await scroll("after-resubscribe", 0)
  await page.goto(url + "?live")
  await page.waitForFunction(() => Boolean(window.commands))
  const removal = [await read("initial")]
  await page.evaluate(() => window.setExtra(true))
  removal.push(await read("register"))
  await scroll("partial", 20, removal)
  await scroll("return", 0, removal)
  await page.evaluate(() => window.setOld(false))
  removal.push(await read("remove-old"))
  await page.evaluate(() => window.commands.scrollToEnd({ behavior: "instant" }))
  removal.push(await read("end"))
  const sources = Object.fromEntries(await Promise.all([
    "reference/message-scroller-registration.html", "reference/message-scroller-registration.tsx",
    "reference/capture-message-scroller-registration.mjs", "upstream/base/message-scroller.tsx",
    "upstream/shadcn-react-0.3.1/src/message-scroller/use-message-scroller-controller.ts",
  ].map(async name => [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  const output = path.join(repo, "artifacts")
  await fs.mkdir(output, { recursive: true })
  const report = JSON.stringify({ chromium: browser.version(), sources, states, live, removal }, null, 2) + "\n"
  await fs.writeFile(path.join(output, "browser-message-scroller-registration.json"), report)
  if (process.argv.includes("--freeze")) {
    await fs.writeFile(path.join(repo, "tests/fixtures/message-scroller-registration-browser.json"), report)
  }
  console.table([...states, ...live, ...removal])
} finally {
  await browser?.close()
  await server.close()
}
