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
const port = 4277
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-navigation-nested"),
  optimizeDeps: { entries: ["navigation-menu-nested.html"] }, server: { port, strictPort: true } })

async function observe(browser, style, mode, cancel) {
  const page = await browser.newPage({ viewport: { width: 760, height: 540 } })
  const byId = id => page.getByTestId(id)
  const identity = `${style}-${mode}-${cancel || "normal"}`
  try {
    await page.goto(`http://127.0.0.1:${port}/navigation-menu-nested.html?style=${style}&mode=${mode}&cancel=${cancel}`)
    await byId("browse").waitFor()
    await page.evaluate(() => document.fonts.ready)
    const phases = []
    for (const [phase, target, key, focus] of [
      ["outer-open", "browse", "ArrowDown", "overview"],
      ["nested-right", "versions", "ArrowRight", "settings"],
      ["nested-down", null, "ArrowDown", "support"],
      ["outer-wrap-forward", null, "ArrowDown", "overview"],
      ["outer-wrap-back", null, "ArrowUp", "support"],
      ["nested-enter", "versions", "Enter", "current"],
      ["nested-wrap-back", null, "ArrowLeft", "history"],
      ["nested-wrap-forward", null, "ArrowRight", "current"],
      ["keep-open", "current", "Enter", "current"],
      ["nested-escape", null, "Escape", "versions"],
      ["nested-reopen", "versions", "Enter", "current"],
      ["cascade-close", "history", "Enter", null],
    ]) {
      if (target) await byId(target).focus()
      await page.keyboard.press(key)
      await page.evaluate(async () => {
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
        await Promise.allSettled(document.getAnimations().map(animation => animation.finished))
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
      })
      const state = await page.evaluate(() => {
        const node = id => document.querySelector(`[data-testid="${id}"]`)
        const nodes = [...document.querySelectorAll("[data-testid]")]
          .filter(element => element.getClientRects().length)
          .map(element => {
            const { x, y, width, height } = element.getBoundingClientRect()
            return { id: element.dataset.testid, box: { x, y, width, height } }
          })
        return {
          focus: document.activeElement?.dataset.testid ?? null,
          primary: node("primary").tagName, nested: node("nested")?.tagName ?? null,
          expanded: [node("browse").getAttribute("aria-expanded") === "true",
            node("versions")?.getAttribute("aria-expanded") === "true"],
          events: [...window.nestedNavigationEvents],
          nodes,
        }
      })
      if (focus) assert.equal(state.focus, focus, `${identity}/${phase}`)
      assert.equal(state.primary, "NAV")
      assert.equal(state.nested, state.expanded[0] ? "DIV" : null)
      phases.push({ phase, ...state })
      if (!cancel && phase === "nested-enter") {
        await page.screenshot({ path: path.join(output, `browser-navigation-menu-nested-${identity}.png`) })
      }
      if (!cancel && style === "nova" && mode === "light" && phase === "nested-right") {
        await page.screenshot({ path: path.join(output, `browser-navigation-menu-nested-${identity}-settings.png`) })
      }
    }
    const end = phases.at(-1)
    assert.deepEqual(end.expanded, [!!cancel, cancel === "nested"], identity)
    if (cancel) assert.equal(end.focus, cancel === "nested" ? "history" : "versions", identity)
    else assert.ok(end.focus === "browse" || end.focus === null, identity)
    assert.deepEqual(end.events.slice(-(cancel === "nested" ? 2 : 3)),
      cancel === "nested" ? ["link:/history", "nested:-:link-press"]
        : ["link:/history", "nested:-:link-press", "primary:-:link-press"], identity)
    return { style, mode, cancel, phases }
  } finally {
    await page.close()
  }
}

let browser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const reports = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) reports.push(await observe(browser, style, mode, ""))
  }
  for (const cancel of ["nested", "primary"]) reports.push(await observe(browser, "nova", "light", cancel))
  const sources = Object.fromEntries(await Promise.all([
    "reference/capture-navigation-menu-nested.mjs", "reference/navigation-menu-nested.html",
    "reference/navigation-menu-nested.tsx", "reference/document-theme.ts", "reference/package-lock.json",
    "reference/generated/reference.css", "upstream/base/navigation-menu.tsx",
    "upstream/styles/nova.css", "upstream/styles/vega.css", "assets/Inter.ttf",
  ].map(async name => [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  await fs.writeFile(path.join(output, "browser-navigation-menu-nested.json"),
    JSON.stringify({ chromium: browser.version(), sources, reports }, null, 2) + "\n")
  console.log(`Captured ${reports.length} Nested Navigation Menu scenes`)
} finally {
  await browser?.close()
  await server.close()
}
