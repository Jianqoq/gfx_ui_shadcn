import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"
import { captureSpace } from "./select-trigger-space.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["select-trigger-availability.html"] },
  server: { host: "127.0.0.1", port: 4328, strictPort: true },
})
const url = "http://127.0.0.1:4328/select-trigger-availability.html"
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  const spaceReports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 500, height: 180 } })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    await page.goto(url + "?" + new URLSearchParams({ style, mode }))
    const trigger = page.getByTestId("subject")
    const before = page.getByTestId("before")
    await trigger.waitFor()
    const focused = () => page.evaluate(() => document.activeElement.dataset.testid ?? "")
    const expanded = async () => (await trigger.getAttribute("aria-expanded")) === "true"
    const color = () => trigger.evaluate(node => getComputedStyle(node).backgroundColor)
    const frames = () => page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    const { x, y, width, height } = await trigger.boundingBox()
    const center = [x + width / 2, y + height / 2]

    assert.equal(await trigger.getAttribute("aria-disabled"), "true")
    await before.focus()
    await page.keyboard.press("Tab")
    const disabledTab = await focused()
    await trigger.evaluate(node => node.focus())
    const programmatic = await focused()
    const focusVisible = await trigger.evaluate(node => node.matches(":focus-visible"))
    const disabledKeys = []
    for (const key of ["Enter", "Space", "ArrowDown", "Home", "b"]) {
      await page.keyboard.press(key)
      disabledKeys.push(await expanded())
    }
    await before.focus()
    const rest = await color()
    await page.mouse.move(...center)
    const hovered = (await color()) !== rest
    await page.mouse.down()
    await frames()
    const disabledPointerOpen = await expanded()
    const disabledPointerFocus = await focused()
    await page.mouse.up()

    await page.getByTestId("enable").evaluate(node => node.click())
    await page.keyboard.press("Tab")
    const enabledTab = await focused()
    await page.keyboard.press("Enter")
    const enabledKeyOpen = await expanded()
    await page.keyboard.press("Escape")
    assert.equal(await expanded(), false)
    await page.getByRole("listbox").waitFor({ state: "hidden" })
    const rendered = await trigger.boundingBox()
    await page.mouse.move(rendered.x + rendered.width / 2, rendered.y + rendered.height / 2)
    await page.mouse.down()
    await frames()
    const enabledPointerOpen = await expanded()
    await page.mouse.up()

    assert.deepEqual(errors, [])
    assert.deepEqual([disabledTab, programmatic, focusVisible], ["after", "subject", true])
    assert(disabledKeys.every(value => value === false))
    assert.equal(disabledPointerOpen, false)
    assert.equal(disabledPointerFocus, "before")
    assert.deepEqual([enabledTab, enabledKeyOpen, enabledPointerOpen], ["subject", true, true])
    reports.push({
      style, mode, disabledTab, programmatic, focusVisible, disabledKeys, hovered,
      disabledPointerOpen, disabledPointerFocus, enabledTab, enabledKeyOpen, enabledPointerOpen,
    })
    await page.close()
    for (const native of [true, false]) {
      spaceReports.push(await captureSpace(browser, url, style, mode, native))
    }
  }
  const files = [
    "upstream/base/select.tsx",
    "reference/node_modules/@base-ui/react/select/trigger/SelectTrigger.mjs",
    "reference/node_modules/@base-ui/react/internals/use-button/useButton.mjs",
    "reference/node_modules/@base-ui/react/utils/popups/interactions/useTypeahead.mjs",
    "reference/capture-select-trigger-availability.mjs", "reference/select-trigger-space.mjs",
    "reference/select-trigger-availability.html", "reference/select-trigger-availability.tsx",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-trigger-availability-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports, spaceReports }, null, 2) + "\n")
  const keyCases = spaceReports.reduce((total, scene) => total + scene.phases.length, 0)
  console.log(`${reports.length} official availability scenes and ${keyCases} keyboard cases captured`)
} finally {
  await browser?.close()
  await server.close()
}
