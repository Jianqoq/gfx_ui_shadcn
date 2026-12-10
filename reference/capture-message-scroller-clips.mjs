import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const port = 4291
const server = await createServer({
  root, configFile: path.join(root, "message-scroller.vite.config.mjs"),
  configLoader: "runner", cacheDir: path.join(repo, "artifacts/.vite-message-scroller-clips"),
  optimizeDeps: { entries: ["message-scroller-clips.html"] },
  server: { port, strictPort: true, host: "127.0.0.1" },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const states = []
  const cases = [
    { name: "clear", contentClips: false, wrapperClips: false, gap: 1 },
    { name: "wrapper-clipped", contentClips: false, wrapperClips: true, gap: 1 },
    { name: "content-clipped", contentClips: true, wrapperClips: false, gap: 1 },
    { name: "both-clipped", contentClips: true, wrapperClips: true, gap: 1 },
    { name: "touching", contentClips: true, wrapperClips: true, gap: 0 },
    { name: "one-pixel-visible", contentClips: true, wrapperClips: true, gap: -1 },
  ]
  for (const scene of cases) {
    const page = await browser.newPage({ viewport: { width: 520, height: 320 } })
    try {
      await page.goto(`http://127.0.0.1:${port}/message-scroller-clips.html?${new URLSearchParams(scene)}`)
      await page.waitForFunction(() => Boolean(window.visibility))
      const state = await page.evaluate(async () => {
        for (let frame = 0; frame < 5; frame++) {
          await new Promise(resolve => requestAnimationFrame(resolve))
        }
        const box = id => document.querySelector(`[data-testid="${id}"]`).getBoundingClientRect()
        const viewport = box("viewport")
        const bounds = Object.fromEntries(["content", "row", "wrapper", "nested", "tail"].map(id => {
          const {x, y, width, height} = box(id)
          return [id, { x: x - viewport.x, y: y - viewport.y, width, height }]
        }))
        return { ...window.visibility, bounds }
      })
      states.push({ ...scene, ...state })
    } finally {
      await page.close()
    }
  }
  assert.deepEqual(states[0].visibleMessageIds, ["shared", "tail"])
  const sources = Object.fromEntries(await Promise.all([
    "reference/message-scroller-clips.html", "reference/message-scroller-clips.tsx",
    "reference/capture-message-scroller-clips.mjs", "upstream/base/message-scroller.tsx",
    "reference/message-scroller.vite.config.mjs", "reference/package-lock.json",
    "upstream/shadcn-react-0.3.1/src/message-scroller/use-message-scroller-controller.ts",
  ].map(async name => [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  const report = JSON.stringify({ chromium: browser.version(), sources, states }, null, 2) + "\n"
  await fs.writeFile(path.join(repo, "artifacts/browser-message-scroller-clips.json"), report)
  if (process.argv.includes("--freeze")) {
    await fs.writeFile(path.join(repo, "tests/fixtures/message-scroller-clips-browser.json"), report)
  }
  for (const {name, visibleMessageIds} of states) console.log(name, visibleMessageIds)
} finally {
  await browser?.close()
  await server.close()
}
