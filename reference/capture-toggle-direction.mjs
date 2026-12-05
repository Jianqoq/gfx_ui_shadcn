import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const artifacts = path.join(repo, "artifacts")
await fs.mkdir(artifacts, { recursive: true })
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["toggle-direction.html"] },
  server: { host: "127.0.0.1", port: 4289, strictPort: true },
})
const names = ["start", "end", "local", "joined-a", "joined-b", "joined-c", "vertical-x", "vertical-y"]
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 420, height: 450 }, deviceScaleFactor: 1 })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    await page.goto("http://127.0.0.1:4289/toggle-direction.html?" + new URLSearchParams({ style, mode }))
    const testid = id => page.getByTestId(id)
    await testid("start").waitFor()
    await page.evaluate(() => document.fonts.ready)
    const snapshot = selected => page.evaluate(ids => ids.map(id => {
      const node = document.querySelector('[data-testid="' + id + '"]')
      const s = getComputedStyle(node)
      const {x, y, width, height} = node.getBoundingClientRect()
      const child = part => {
        const b = node.querySelector('[data-part="' + part + '"]')?.getBoundingClientRect()
        return b ? [b.x - x, b.y - y, b.width, b.height] : null
      }
      return {
        id, box: [x, y, width, height], label: child("label"), icon: child("icon"),
        direction: s.direction,
        padding: [s.paddingLeft, s.paddingRight].map(parseFloat),
        borders: [s.borderLeftWidth, s.borderTopWidth, s.borderRightWidth, s.borderBottomWidth].map(parseFloat),
        radii: [s.borderTopLeftRadius, s.borderTopRightRadius, s.borderBottomRightRadius, s.borderBottomLeftRadius].map(parseFloat),
        transition: [s.transitionProperty, s.transitionDuration, s.transitionTimingFunction],
        transform: s.transform, pressed: node.getAttribute("aria-pressed") === "true",
        focused: node === document.activeElement,
      }
    }), selected)
    const phases = []
    const read = async (action, phase, focus = null) => {
      const items = await snapshot(names)
      assert.deepEqual(items.filter(item => item.focused).map(item => item.id), focus ? [focus] : [], phase)
      assert.ok(items.every(item => item.transform === "none"), phase)
      phases.push({ action, phase, items })
      return items
    }
    const initial = await read(null, "ltr")
    const expectedTransition = style === "nova" ? "all" : "color, box-shadow"
    assert.equal(initial[0].transition[0], expectedTransition)
    assert.equal(initial[0].transition[1], "0.15s")
    assert.equal(initial[0].transition[2], "cubic-bezier(0.4, 0, 0.2, 1)")
    assert.deepEqual(initial[0].padding, [6, 10])
    assert.deepEqual(initial[1].padding, [10, 8])
    assert.ok(initial[0].icon[0] < initial[0].label[0])
    assert.ok(initial[1].icon[0] > initial[1].label[0])
    await testid("layout").click()
    await testid("joined-b").focus()
    const rtl = await read("rtl-layout", "rtl-with-ltr-keys", "joined-b")
    assert.ok(rtl[0].icon[0] > rtl[0].label[0])
    assert.ok(rtl[1].icon[0] < rtl[1].label[0])
    assert.ok(rtl[2].icon[0] < rtl[2].label[0])
    assert.ok(rtl[3].box[0] > rtl[4].box[0])
    assert.ok(rtl[6].box[1] < rtl[7].box[1])
    for (let index = 0; index < rtl.length; index++) {
      assert.deepEqual(rtl[index].padding, initial[index].padding)
      assert.deepEqual(rtl[index].borders, initial[index].borders)
      assert.deepEqual(rtl[index].radii, initial[index].radii)
    }
    await page.keyboard.press("ArrowRight")
    await read("right", "ltr-key-forward", "joined-c")
    await testid("keys").click()
    await testid("joined-b").focus()
    await page.keyboard.press("ArrowRight")
    await read("rtl-keys-and-right", "rtl-key-backward", "joined-a")
    await page.mouse.move(15, 410)
    await page.screenshot({
      path: path.join(artifacts, ["browser-toggle-direction", style, mode].join("-") + ".png"),
      animations: "disabled",
    })
    await testid("layout").click()
    await testid("joined-b").focus()
    await page.keyboard.press("ArrowRight")
    await read("ltr-layout-and-right", "rtl-keys-with-ltr-layout", "joined-a")
    await testid("start").hover()
    await page.mouse.down()
    assert.equal((await read("press-start", "held", "start"))[0].pressed, false)
    await page.mouse.up()
    assert.equal((await read("release-start", "pressed", "start"))[0].pressed, true)
    assert.deepEqual(errors, [])
    reports.push({ style, mode, phases })
    await page.close()
  }
  const paths = [
    "upstream/base/toggle.tsx", "upstream/base/toggle-group.tsx", "upstream/base/button.tsx",
    "upstream/styles/nova.css", "upstream/styles/vega.css", "reference/package-lock.json",
    "reference/generate.mjs", "reference/toggle-direction.html", "reference/toggle-direction.tsx",
    "reference/capture-toggle-direction.mjs",
    "reference/node_modules/@base-ui/react/toggle/Toggle.mjs",
    "reference/node_modules/@base-ui/react/toggle-group/ToggleGroup.mjs",
    "reference/node_modules/@base-ui/react/direction-provider/DirectionProvider.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(paths.map(async file =>
    [file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex")])))
  await fs.writeFile(path.join(repo, "tests/fixtures/toggle-direction-browser.json"), JSON.stringify({
    browser: await browser.version(), sources, reports,
  }, null, 2) + "\n")
  console.log(reports.length + " Toggle direction scenes / " + reports.reduce((n, report) => n + report.phases.length, 0) + " states")
} finally {
  await browser?.close()
  await server.close()
}
