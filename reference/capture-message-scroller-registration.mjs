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
  await page.goto(`http://127.0.0.1:${port}/message-scroller-registration.html`)
  await page.waitForFunction(() => Boolean(window.commands))
  const result = []
  for (const phase of ["default", "end", "start", "id-jump"]) {
    await page.evaluate(phase => {
      if (phase === "end") window.commands.scrollToEnd({ behavior: "instant" })
      if (phase === "start") window.commands.scrollToStart({ behavior: "instant" })
      if (phase === "id-jump") window.commands.scrollToMessage("shared", { behavior: "instant", align: "start" })
    }, phase)
    const sample = await page.evaluate(async () => {
      for (let frame = 0; frame < 5; frame++) {
        await new Promise(resolve => requestAnimationFrame(resolve))
      }
      const viewport = document.querySelector('[data-testid="viewport"]')
      return { position: viewport.scrollTop, ...window.visibility }
    })
    result.push({ phase, ...sample })
  }
  assert(result[0].position === 0 && result[1].position > 0)
  assert(result[3].position > result[1].position, "the registered last row can align at the top")
  const sources = Object.fromEntries(await Promise.all([
    "reference/message-scroller-registration.html", "reference/message-scroller-registration.tsx",
    "reference/capture-message-scroller-registration.mjs", "upstream/base/message-scroller.tsx",
    "upstream/shadcn-react-0.3.1/src/message-scroller/use-message-scroller-controller.ts",
  ].map(async name => [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  const output = path.join(repo, "artifacts")
  await fs.mkdir(output, { recursive: true })
  const report = JSON.stringify({ chromium: browser.version(), sources, states: result }, null, 2) + "\n"
  await fs.writeFile(path.join(output, "browser-message-scroller-registration.json"), report)
  if (process.argv.includes("--freeze")) {
    await fs.writeFile(path.join(repo, "tests/fixtures/message-scroller-registration-browser.json"), report)
  }
  console.log(JSON.stringify(result))
} finally {
  await browser?.close()
  await server.close()
}
