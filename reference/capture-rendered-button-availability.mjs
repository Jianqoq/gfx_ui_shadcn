import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const profiles = [
  "button-native", "button-custom", "button-focusable",
  "toggle-native", "toggle-custom", "group-native", "group-custom",
]
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: {
    entries: ["rendered-button-availability.html"],
    include: [
      "react", "react/jsx-runtime", "react/jsx-dev-runtime", "react-dom", "react-dom/client",
      "@base-ui/react/button", "@base-ui/react/toggle", "@base-ui/react/toggle-group",
      "class-variance-authority", "clsx", "tailwind-merge",
    ],
  },
  server: { host: "127.0.0.1", port: 4324, strictPort: true },
})
async function captureSpace(page, subject, before, count, profile) {
  await page.mouse.move(480, 145)
  const setEnabled = enabled => page.getByTestId(enabled ? "enable" : "disable").evaluate(node => node.click())
  const phases = []
  for (const name of ["transfer", "transfer-repeat", "hold", "blur-return", "disable", "disable-enable"]) {
    await before.focus()
    if (!name.startsWith("transfer")) await subject.focus()
    const start = await count()
    await page.keyboard.down("Space")
    const down = await count() - start
    if (name.startsWith("transfer") || name === "blur-return") {
      if (name === "blur-return") await before.focus()
      await subject.focus()
    }
    if (name === "transfer-repeat" || name === "hold") await page.keyboard.down("Space")
    const repeated = await count() - start
    if (name.startsWith("disable")) {
      await setEnabled(false)
      // Compare a committed disabled frame on both platforms before restoring availability.
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    }
    if (name === "disable-enable") {
      await setEnabled(true)
      await subject.focus()
    }
    await page.keyboard.up("Space")
    const up = await count() - start
    if (name === "disable") await setEnabled(true)
    if (!profile.startsWith("group-")) assert.equal(repeated, 0, `${profile}/${name} pressed`)
    phases.push({ name, down, repeated, up })
  }
  return phases
}
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const profile of profiles) {
    const page = await browser.newPage({ viewport: { width: 500, height: 160 }, deviceScaleFactor: 1 })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    await page.goto("http://127.0.0.1:4324/rendered-button-availability.html?" + new URLSearchParams({style, mode, profile}))
    const subject = page.getByTestId("subject")
    const before = page.getByTestId("before")
    await subject.waitFor()
    const focus = () => page.evaluate(() => document.activeElement.dataset.testid ?? "")
    const count = async () => Number(await page.getByTestId("count").textContent())
    const paint = () => subject.evaluate(node => {
      const css = getComputedStyle(node)
      return {
        nativeDisabled: node.matches(":disabled"),
        ariaDisabled: node.getAttribute("aria-disabled") === "true",
        opacity: Number(css.opacity),
      }
    })
    const initial = await paint()
    const restingColor = await subject.evaluate(node => getComputedStyle(node).backgroundColor)
    await before.focus()
    await page.keyboard.press("Tab")
    const tabTarget = await focus()
    await before.focus()
    await subject.evaluate(node => node.focus())
    const programmaticallyFocusable = await focus() === "subject"
    await page.keyboard.press("Enter")
    await page.keyboard.down("Space")
    const disabledKeyboardMoved = await subject.evaluate(node => getComputedStyle(node).translate !== "none")
    await page.keyboard.up("Space")
    const disabledKeyboardCount = await count()
    await before.focus()
    const {x,y,width,height} = await subject.boundingBox()
    await page.mouse.move(x + width / 2, y + height / 2)
    const hoverPaint = await subject.evaluate(node => getComputedStyle(node).backgroundColor)
    await page.mouse.click(x + width / 2, y + height / 2)
    const retainedPointerFocus = await focus() === "before"
    const disabledPointerCount = await count()
    await page.getByTestId("enable").evaluate(node => node.click())
    await page.mouse.click(x + width / 2, y + height / 2)
    const enabledCount = await count()
    const enabledFocused = await focus() === "subject"
    const space = await captureSpace(page, subject, before, count, profile)
    const beforeGate = await count()
    await page.getByTestId("gate").evaluate(node => node.click())
    const fieldset = await paint()
    const fieldsetFocused = await focus() === "subject"
    await before.focus()
    await subject.evaluate(node => node.focus())
    await page.keyboard.press("Enter")
    const fieldsetCount = await count() - beforeGate

    assert.equal(initial.nativeDisabled, profile.endsWith("-native"))
    assert.equal(initial.opacity, initial.nativeDisabled ? 0.5 : 1)
    assert.equal(programmaticallyFocusable, !initial.nativeDisabled)
    assert.equal(enabledCount, 1)
    assert.equal(enabledFocused, true)
    assert.equal(disabledKeyboardMoved, false)
    assert.equal(disabledKeyboardCount, 0)
    assert.equal(disabledPointerCount, 0)
    assert.equal(hoverPaint !== restingColor, !initial.nativeDisabled)
    assert.equal(fieldset.nativeDisabled, !profile.endsWith("-custom"))
    assert.equal(fieldsetCount, fieldset.nativeDisabled ? 0 : 1)
    if (!initial.nativeDisabled) assert.equal(retainedPointerFocus, true)
    assert.deepEqual(errors, [])
    reports.push({
      style, mode, profile, initial, tabTarget, programmaticallyFocusable,
      hoverPaintChanged: hoverPaint !== restingColor, retainedPointerFocus,
      disabledKeyboardMoved, disabledKeyboardCount, disabledPointerCount, enabledCount, enabledFocused,
      fieldset, fieldsetFocused, fieldsetCount, space,
    })
    await page.close()
  }
  const sources = Object.fromEntries(await Promise.all([
    "upstream/base/button.tsx", "upstream/base/toggle.tsx", "upstream/base/toggle-group.tsx",
    "reference/node_modules/@base-ui/react/internals/use-button/useButton.mjs",
    "upstream/styles/nova.css", "upstream/styles/vega.css", "reference/package-lock.json",
    "reference/generate.mjs", "reference/rendered-button-availability.html",
    "reference/rendered-button-availability.tsx", "reference/capture-rendered-button-availability.mjs",
  ].map(async (name) => [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/rendered-button-availability-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  const cases = reports.reduce((total, report) => total + report.space.length, 0)
  console.log(`${reports.length} rendered button availability scenes and ${cases} keyboard cases captured`)
} finally {
  await browser?.close()
  await server.close()
}
