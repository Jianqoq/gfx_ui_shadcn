import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["dialog-action-parity.html"], include: ["@base-ui/react"] },
  server: { host: "127.0.0.1", port: 4361, strictPort: true, watch: null, ws: false }
})

async function record(page, action) {
  await page.evaluate(async () => {
    await document.fonts.ready
    for (const animation of document.getAnimations()) animation.finish()
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
  })
  const state = await page.evaluate(action => {
    const get = id => document.querySelector(`[data-testid="${id}"]`)
    const trigger = get("trigger")
    const close = get("close")
    const paint = element => ({
      height: element.getBoundingClientRect().height,
      fill: getComputedStyle(element).backgroundColor.match(/\d+/g).map(Number),
    })
    return {
      action,
      ...(trigger.classList.contains("archive-action") && {
        paint: { trigger: paint(trigger), close: close && paint(close) },
      }),
      log: get("actions").textContent,
      focused: document.activeElement?.getAttribute("data-testid") ?? null,
      open: trigger.getAttribute("aria-expanded") === "true",
      trigger: {
        tag: trigger.tagName,
        role: trigger.getAttribute("role") ?? "button",
        controlsPopup: trigger.getAttribute("aria-controls") === get("popup")?.id,
      },
      close: close ? { tag: close.tagName, role: close.getAttribute("role") ?? "button" } : null,
    }
  }, action)
  // The open trigger is behind a translucent, blurred backdrop. Compare composited
  // pixels in the middle of the authored padding, away from the caption and border.
  if (state.paint) {
    for (const [id, part] of Object.entries(state.paint)) {
      if (!part) continue
      const box = await page.getByTestId(id).boundingBox()
      const clip = { x: Math.round(box.x + 16), y: Math.round(box.y + box.height / 2), width: 1, height: 1 }
      const pixel = await page.screenshot({ clip })
      part.pixel = await page.evaluate(async bytes => {
        const bitmap = await createImageBitmap(new Blob([Uint8Array.from(bytes)], { type: "image/png" }))
        const ctx = new OffscreenCanvas(1, 1).getContext("2d")
        ctx.drawImage(bitmap, 0, 0)
        bitmap.close()
        return Array.from(ctx.getImageData(0, 0, 1, 1).data).slice(0, 3)
      }, [...pixel])
    }
  }
  return state
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe"
  })
  const reports = {}
  const kinds = ["stock", "rendered", "button", "content", "stacked", "custom-button", "custom-content", "custom-rendered"]
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const surface of kinds) {
    const kind = surface.replace(/^custom-/, "")
    const custom = kind !== surface
    const page = await browser.newPage({ viewport: { width: 540, height: 360 }, reducedMotion: "reduce" })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const url = new URL("http://127.0.0.1:4361/dialog-action-parity.html")
    url.search = new URLSearchParams({ style, mode, kind, custom })
    await page.goto(url.toString(), { waitUntil: "networkidle" })
    const trigger = page.getByTestId("trigger")
    const close = page.getByTestId("close")
    const tag = kind === "rendered" || kind === "stacked" ? "DIV" : "BUTTON"
    const caption = kind === "content" || tag === "DIV"
    const composed = kind === "button" || kind === "content"
    const onTrigger = composed ? "render-trigger,authored-trigger" : "authored-trigger"
    const onClose = composed ? "render-close,authored-close" : "authored-close"
    const phases = []
    await (caption ? trigger.locator("span") : trigger).click()
    phases.push(await record(page, "veto-open"))
    assert.equal(phases[0].trigger.tag, tag)
    assert.equal(phases[0].trigger.role, "button")
    assert.equal(phases[0].open, false)
    assert.equal(phases[0].log, onTrigger)
    await page.keyboard.press("Enter")
    await close.waitFor()
    phases.push(await record(page, "open"))
    // Each Base useButton with nativeButton=false synthesizes its own activation
    // on the same div. Record this upstream composition separately from one-owner roots.
    const keyboard = event => kind === "stacked" ? `${event},${event}` : event
    assert.equal(phases[1].log, `${onTrigger},${keyboard(onTrigger + ",trigger")}`)
    assert.equal(phases[1].open, true)
    assert.equal(phases[1].focused, "close")
    assert.deepEqual(phases[1].close, { tag, role: "button" })
    assert.equal(phases[1].trigger.controlsPopup, true)
    await page.keyboard.down("Space")
    phases.push(await record(page, "close-pressed"))
    assert.equal(phases[2].log, phases[1].log)
    await page.keyboard.up("Space")
    phases.push(await record(page, "veto-close"))
    assert.equal(phases[3].open, true)
    assert.equal(phases[3].log, `${phases[1].log},${onClose}`)
    await (caption ? close.locator("span") : close).click()
    await close.waitFor({ state: "hidden" })
    phases.push(await record(page, "close"))
    assert.equal(phases[4].open, false)
    assert.equal(phases[4].focused, "trigger")
    assert.equal(phases[4].log, `${phases[3].log},${onClose},close`)
    await page.keyboard.down("Space")
    phases.push(await record(page, "trigger-pressed"))
    assert.equal(phases[5].log, phases[4].log)
    assert.equal(phases[5].open, false)
    await page.keyboard.up("Space")
    await close.waitFor()
    phases.push(await record(page, "reopen"))
    assert.equal(phases[6].log, `${phases[5].log},${keyboard(onTrigger + ",trigger")}`)
    assert.equal(phases[6].focused, "close")
    await page.keyboard.press("Enter")
    await close.waitFor({ state: "hidden" })
    phases.push(await record(page, "keyboard-close"))
    assert.equal(phases[7].log, `${phases[6].log},${keyboard(onClose + ",close")}`)
    assert.equal(phases[7].open, false)
    assert.equal(phases[7].focused, "trigger")
    assert.deepEqual(errors, [])
    // Color and density must not affect activation, focus or the controlled popup.
    const actions = phases.map(({ paint, ...state }) => state)
    const report = reports[kind] ??= { profiles: [], phases: actions }
    assert.deepEqual(actions, report.phases, `${style}/${mode}/${surface} actions`)
    if (custom) {
      const paint = {}
      for (const phase of phases) {
        assert.equal(phase.paint.trigger.height, 42)
        assert.deepEqual(phase.paint.trigger.fill, phase.open ? [106, 65, 167] : [19, 101, 142])
        if (phase.open) {
          assert.equal(phase.paint.close.height, 42)
          assert.deepEqual(phase.paint.close.fill, [19, 101, 142])
        }
        const key = phase.open ? "open" : "closed"
        paint[key] ??= phase.paint
        assert.deepEqual(phase.paint, paint[key])
      }
      report.custom ??= { profiles: [], paint }
      assert.deepEqual(paint, report.custom.paint)
      report.custom.profiles.push(`${style}/${mode}`)
    } else {
      report.profiles.push(`${style}/${mode}`)
    }
    await page.close()
    console.log(style, mode, surface, phases.length, "states")
  }
  const files = [
    "upstream/base/dialog.tsx", "upstream/base/button.tsx", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "reference/dialog-action-parity.html", "reference/dialog-action-parity.tsx",
    "reference/capture-dialog-action-parity.mjs", "reference/document-theme.ts",
    "reference/node_modules/@base-ui/react/dialog/trigger/DialogTrigger.mjs",
    "reference/node_modules/@base-ui/react/dialog/close/DialogClose.mjs",
    "reference/node_modules/@base-ui/react/internals/use-button/useButton.mjs",
    "reference/node_modules/@base-ui/react/button/Button.mjs",
    "reference/node_modules/@base-ui/react/merge-props/mergeProps.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async name =>
    [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")]
  )))
  await fs.writeFile(path.join(repo, "tests/fixtures/dialog-action-parity-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
