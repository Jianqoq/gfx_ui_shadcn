import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.dirname(root)
const output = path.join(repo, "artifacts")
const port = 4273
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-message-actions"),
  optimizeDeps: { entries: ["message-actions.html"] }, server: { port, strictPort: true } })
const profiles = ["nova", "vega"].flatMap(style => ["light", "dark"].map(mode => [style, mode]))

async function observe(page, style, mode) {
  await page.goto(`http://127.0.0.1:${port}/message-actions.html?style=${style}&mode=${mode}`)
  await page.evaluate(() => document.fonts.ready)
  const profile = page.getByRole("button", { name: "Open profile" })
  const copy = page.getByRole("button", { name: "Copy" })
  await profile.waitFor()
  await copy.waitFor()
  const phases = []
  for (const [phase, action, focus, count] of [
    ["first-tab", () => page.keyboard.press("Tab"), "profile", 0],
    ["copy-tab", () => page.keyboard.press("Tab"), "copy", 0],
    ["copy-enter", () => page.keyboard.press("Enter"), "copy", 1],
    ["end", () => page.evaluate(() => window.messageChange("end")), "copy", 1],
    ["profile-back", () => page.keyboard.press("Shift+Tab"), "profile", 1],
    ["profile-space", () => page.keyboard.press("Space"), "profile", 2],
    ["profile-click", () => profile.click(), "profile", 3],
    ["footer-hidden", () => page.evaluate(() => window.messageChange("hide")), "profile", 3],
    ["profile-hidden-click", () => profile.click(), "profile", 4],
    ["past-hidden", () => page.keyboard.press("Tab"), "after", 4],
    ["footer-disabled", () => page.evaluate(() => window.messageChange("show")), "after", 4],
    ["skip-disabled", () => page.keyboard.press("Shift+Tab"), "copy", 4],
    ["copy-again", () => page.keyboard.press("Enter"), "copy", 5],
    ["quote-start", () => page.evaluate(() => window.messageChange("quote-start")), "copy", 5],
    ["quote-click", () => page.getByTestId("reply").click(), "reply", 6],
    ["quote-end", () => page.evaluate(() => window.messageChange("quote-end")), "reply", 6],
    ["host-start", () => page.evaluate(() => window.messageChange("host-start")), "reply", 6],
    ["quote-enter", () => page.keyboard.press("Enter"), "reply", 7],
  ]) {
    await action()
    const state = await page.evaluate(() => ({
      focus: document.activeElement?.dataset.testid ?? null,
      events: [...window.messageActions],
      boxes: Object.fromEntries([...document.querySelectorAll("[data-testid]")]
        .filter(node => node.getClientRects().length > 0)
        .map(node => {
          const { x, y, width, height } = node.getBoundingClientRect()
          return [node.dataset.testid, { x, y, width, height }]
        })),
      retryEnabled: !document.querySelector('[data-testid="retry"]').disabled,
    }))
    assert.equal(state.focus, focus, phase)
    assert.equal(state.events.length, count, phase)
    phases.push({ phase, ...state })
    if (phase === "quote-start") {
      const b = state.boxes
      assert.equal(b.reply.x - b["quote-footer"].x, 12)
      assert.equal(b["quote-avatar"].y + b["quote-avatar"].height, b.quote.y + b.quote.height)
    }
    if (phase === "end" || phase === "quote-start") {
      // Native capture waits for idle. Wait for focus and hover transitions here too,
      // otherwise the screenshot can still show the previously focused button.
      await page.evaluate(async () => {
        await new Promise(requestAnimationFrame)
        await Promise.all(document.getAnimations().map(animation => animation.finished))
      })
      const portal = phase === "quote-start"
      const file = `browser-message-actions-${style}-${mode}${portal ? "-portal" : ""}.png`
      await page.screenshot({ path: path.join(output, file),
        clip: { x: 16, y: 16, width: 376, height: portal ? 308 : 180 } })
    }
  }
  assert.deepEqual(phases.at(-1).events, ["copy", "profile", "profile", "profile", "copy", "reply", "reply"])
  return { style, mode, phases }
}

let browser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const reports = []
  for (const [style, mode] of profiles) {
    const page = await browser.newPage({ viewport: { width: 520, height: 360 } })
    reports.push(await observe(page, style, mode))
    await page.close()
  }
  const sources = Object.fromEntries(await Promise.all([
    "reference/message-actions.html", "reference/message-actions.tsx", "reference/capture-message-actions.mjs",
    "reference/document-theme.ts", "reference/generate.mjs", "reference/vite.config.mjs",
    "reference/package-lock.json", "reference/generated/reference.css", "assets/Inter.ttf",
    "reference/generated/components/message.tsx", "reference/generated/components/button.tsx",
    "upstream/base/message.tsx", "upstream/base/button.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
  ].map(async name => [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  await fs.writeFile(path.join(output, "browser-message-actions.json"),
    JSON.stringify({ chromium: browser.version(), sources, reports }, null, 2) + "\n")
  console.log(`Message interactions captured for ${reports.length} themes`)
} finally {
  await browser?.close()
  await server.close()
}
