import "./generate.mjs"
import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"

const root = import.meta.dirname
const repo = path.dirname(root)
const output = path.join(repo, "artifacts")
const port = 4280
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-popover-clipping"),
  optimizeDeps: { entries: ["popover-clipping.html"] }, server: { port, strictPort: true } })

async function settle(page) {
  await page.evaluate(async () => {
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
    await Promise.allSettled(document.getAnimations().map(animation => animation.finished))
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
  })
}

async function state(page, phase) {
  await settle(page)
  return page.evaluate(phase => {
    const node = id => document.querySelector(`[data-testid="${id}"]`)
    const box = element => {
      if (!element) return null
      const { x, y, width, height } = element.getBoundingClientRect()
      return { x, y, width, height }
    }
    const positioner = node("content")?.parentElement
    const action = node("action")
    const actionBox = box(action)
    const hit = actionBox && document.elementFromPoint(actionBox.x + actionBox.width / 2,
      actionBox.y + actionBox.height / 2)
    return {
      phase, anchor: box(node("anchor")), clip: box(node("clip")), popup: box(node("content")),
      expanded: node("anchor")?.getAttribute("aria-expanded") ?? null,
      anchorHidden: positioner?.hasAttribute("data-anchor-hidden") ?? null,
      side: positioner?.dataset.side ?? null,
      visibility: positioner ? getComputedStyle(positioner).visibility : null,
      opacity: positioner ? Number(getComputedStyle(positioner).opacity) : null,
      pointerEvents: positioner ? getComputedStyle(positioner).pointerEvents : null,
      actionHit: !!action && action.contains(hit),
      focus: document.activeElement?.dataset.testid ?? null,
      events: [...window.popoverClippingEvents],
    }
  }, phase)
}

async function observe(browser, late) {
  const page = await browser.newPage({ viewport: { width: 640, height: 480 } })
  try {
    await page.goto(`http://127.0.0.1:${port}/popover-clipping.html?${late ? "late" : ""}`)
    await page.waitForFunction(() => typeof window.setAnchorOffset === "function")
    await page.evaluate(() => document.fonts.ready)
    const phases = []
    if (late) {
      phases.push(await state(page, "late-absent"))
      await page.screenshot({ path: path.join(output, "browser-popover-late-anchor.png") })
      await page.evaluate(() => window.setAnchorPresent(true))
      await page.getByTestId("anchor").waitFor()
      phases.push(await state(page, "late-mount"))
    } else {
      await page.getByTestId("anchor").click()
      await page.getByTestId("content").waitFor()
      phases.push(await state(page, "visible"))
      for (const [phase, y] of [["partially-clipped", 43], ["ancestor-hidden", 70],
        ["viewport-hidden", 480], ["restored", 10]]) {
        await page.evaluate(y => window.setAnchorOffset(y), y)
        await page.waitForFunction(y => {
          const clip = document.querySelector('[data-testid="clip"]')
          const anchor = document.querySelector('[data-testid="anchor"]')
          return Math.abs(anchor.getBoundingClientRect().top - clip.getBoundingClientRect().top
            - clip.clientTop - y) < 0.01
        }, y)
        // Moving between two fully clipped positions does not change the intersection ratio.
        // Resize the actual browser viewport so Floating UI recomputes that placement.
        await page.setViewportSize({ width: 641, height: 480 })
        await page.setViewportSize({ width: 640, height: 480 })
        if (phase === "restored") {
          await page.waitForFunction(() => !document.querySelector('[data-testid="content"]')
            .parentElement.hasAttribute("data-anchor-hidden"))
        }
        phases.push(await state(page, phase))
        if (phase === "ancestor-hidden") {
          await page.screenshot({ path: path.join(output, "browser-popover-clipping.png") })
        }
      }
      assert.equal(phases[2].anchorHidden, true)
      assert.equal(phases[1].anchorHidden, false)
      assert.equal(phases[4].anchorHidden, false)
    }
    return { late, phases }
  } finally {
    await page.close()
  }
}

let browser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const reports = [await observe(browser, false), await observe(browser, true)]
  const sources = Object.fromEntries(await Promise.all([
    "reference/capture-popover-clipping.mjs", "reference/popover-clipping.html", "reference/popover-clipping.tsx",
    "reference/document-theme.ts", "reference/package-lock.json", "reference/generated/reference.css", "upstream/base/popover.tsx",
    "upstream/styles/nova.css", "assets/Inter.ttf",
  ].map(async name => [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  await fs.writeFile(path.join(output, "browser-popover-clipping.json"), JSON.stringify({
    chromium: browser.version(), sources, reports,
  }, null, 2) + "\n")
  console.log(reports.flatMap(r => r.phases).map(({ phase, anchorHidden, visibility, actionHit, focus, popup }) =>
    ({ phase, anchorHidden, visibility, actionHit, focus, popup })))
} finally {
  await browser?.close()
  await server.close()
}
