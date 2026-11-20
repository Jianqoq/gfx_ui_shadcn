// Measure installed source layout and real keyboard/pointer behavior.
import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const capture = process.argv.includes("--capture")
const artifacts = path.resolve(root, "../artifacts")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-button-group-input-group"),
  optimizeDeps: { entries: [path.join(root, "button-group-input-group.html")] },
  server: { port: 4344, strictPort: true },
})
async function measureGroups(page) {
  return page.locator("[data-group]").evaluateAll(groups => groups.map(group => {
    const origin = group.getBoundingClientRect()
    function bounds(node, relative = origin) {
      const box = node.getBoundingClientRect()
      return [box.x - relative.x, box.y - relative.y, box.width, box.height]
    }
    const members = Array.from(group.querySelectorAll(":scope > [data-member]"), item => {
      const css = getComputedStyle(item)
      const outline = [css.borderTopLeftRadius, css.borderTopRightRadius, css.borderBottomRightRadius, css.borderBottomLeftRadius,
        css.borderTopWidth, css.borderRightWidth, css.borderBottomWidth, css.borderLeftWidth].map(parseFloat)
      const input = item.querySelector("[data-input]")
      const addon = item.querySelector("[data-addon]")
      return { name: item.dataset.member, bounds: bounds(item), outline,
        ...(input ? { input: bounds(input, item.getBoundingClientRect()), addon: bounds(addon, item.getBoundingClientRect()) } : {}) }
    })
    return { name: group.dataset.group, width: origin.width, members }
  }))
}

async function measureIntrinsic(page) {
  return page.locator("[data-group=single] [data-input]").evaluate(input => {
    const box = () => input.getBoundingClientRect().width
    const initial = box()
    const original = input.value
    input.value = "Cash held in this account, with a long value that would otherwise expand the control"
    const changedValue = box()
    const widths = [1, 10, 20, 30].map(size => {
      input.size = size
      return [size, box()]
    })
    input.removeAttribute("size")
    input.value = original
    return { initial, changedValue, widths }
  })
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 520, height: 640 } })
  if (capture) await fs.mkdir(artifacts, { recursive: true })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const orientation of ["horizontal", "vertical"]) {
    const variant = [style, mode, orientation].join("-")
    await page.setViewportSize({ width: 520, height: 640 })
    await page.goto("http://127.0.0.1:4344/button-group-input-group.html?" + new URLSearchParams({ style, mode, orientation }))
    await page.locator("[data-group=intrinsic]").waitFor()
    await page.evaluate(() => document.fonts.ready)
    const groups = await measureGroups(page)
    const seam = orientation === "horizontal" ? 7 : 4
    const start = orientation === "horizontal" ? [0, 3] : [0, 1]
    const end = orientation === "horizontal" ? [1, 2] : [2, 3]
    for (const group of groups) group.members.forEach((member, index) => {
      assert.equal(member.outline[seam], index === 0 ? 1 : 0)
      for (const corner of start) assert.equal(member.outline[corner] > 0, index === 0)
      for (const corner of end) assert.equal(member.outline[corner] > 0, index === group.members.length - 1)
    })
    assert.equal(groups[1].width, 320)
    if (capture) await page.screenshot({ path: path.join(artifacts, "browser-button-group-input-group-" + variant + ".png") })

    const middle = page.locator("[data-group=middle]")
    const amount = middle.locator("[data-member=amount]")
    const editor = amount.getByRole("textbox")
    await middle.getByRole("button", { name: "Prev" }).focus()
    await page.keyboard.press("Tab")
    assert.equal(await editor.evaluate(e => e.matches(":focus-visible")), true)
    const selection = () => editor.evaluate(e => [e.selectionStart, e.selectionEnd])
    assert.deepEqual(await selection(), [0, 4])
    assert.equal(await amount.evaluate(e => getComputedStyle(e).zIndex), "auto")
    await page.waitForFunction(() => {
      const group = document.querySelector("[data-group=middle] [data-member=amount]")
      return getComputedStyle(group).getPropertyValue("--tw-ring-shadow").includes("3px")
    })
    if (capture) await page.screenshot({ path: path.join(artifacts, "browser-button-group-input-group-" + variant + "-focus.png") })
    await page.keyboard.press("End")
    await page.keyboard.type(" account")
    assert.equal(await editor.inputValue(), "Cash account")
    await page.keyboard.press("Tab")
    const next = middle.getByRole("button", { name: "Next" })
    assert.equal(await next.evaluate(e => e.matches(":focus-visible") && getComputedStyle(e).zIndex === "10"), true)
    await page.keyboard.press("Shift+Tab")
    assert.deepEqual(await selection(), [0, 12])
    await page.keyboard.type("Wire")
    assert.equal(await editor.inputValue(), "Wire")
    await page.keyboard.press("Tab")
    await middle.locator("[data-addon]").click()
    assert.equal(await editor.evaluate(e => e === document.activeElement), true)
    assert.deepEqual(await selection(), [4, 4])
    await page.keyboard.type(" USD")
    assert.equal(await editor.inputValue(), "Wire USD")
    const intrinsic = await measureIntrinsic(page)
    assert.equal(intrinsic.initial, intrinsic.changedValue)
    assert.equal(intrinsic.initial, intrinsic.widths[2][1])
    assert.ok(intrinsic.widths[0][1] < intrinsic.widths[1][1])
    assert.ok(intrinsic.widths[1][1] < intrinsic.widths[2][1])
    assert.ok(intrinsic.widths[2][1] < intrinsic.widths[3][1])
    const responsive = []
    for (const width of [920, 320]) {
      await page.setViewportSize({ width, height: 640 })
      const responsiveGroups = await measureGroups(page)
      const editorMetrics = await measureIntrinsic(page)
      assert.equal(editorMetrics.initial, editorMetrics.changedValue)
      assert.equal(editorMetrics.initial, editorMetrics.widths[2][1])
      responsive.push({ width, intrinsic: editorMetrics, groups: responsiveGroups })
    }
    profiles.push({ style, mode, orientation, intrinsic, groups, responsive })
  }
  // Isolate width:fit-content overflow from the React registry and the native editor.
  const bareWidths = await page.evaluate(() => {
    function box(css, ...children) {
      const element = document.createElement("div")
      element.style.cssText = css
      element.append(...children)
      return element
    }
    const start = box("width:52px;flex-shrink:0")
    const end = box("width:52px;flex-shrink:0")
    const measure = box("display:grid;contain:inline-size;grid-template-columns:minmax(0,278px) 1fr;width:100%;min-width:0")
    const input = box("display:flex;width:100%;min-width:0", measure)
    const row = box("display:flex;width:fit-content;height:32px", start, input, end)
    const root = box("display:flex;flex-direction:column;align-items:flex-start;width:280px", row)
    document.body.append(root)
    const widths = [root, row, input].map(element => element.getBoundingClientRect().width)
    root.remove()
    return widths
  })
  assert.deepEqual(bareWidths, [280, 280, 176])
  const sources = {}
  for (const file of [
    "upstream/base/button-group.tsx",
    "upstream/base/input-group.tsx",
    "upstream/base/input.tsx",
    "upstream/styles/nova.css",
    "upstream/styles/vega.css",
    "assets/Inter.ttf",
    "reference/package-lock.json",
  ]) {
    sources[file] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", file))).digest("hex")
  }
  // Keep individual geometry records on a line so oracle changes are compact and reviewable.
  const lines = ['{', '  "sources": ' + JSON.stringify(sources) + ',', '  "profiles": [']
  profiles.forEach(({ style, mode, orientation, intrinsic, groups, responsive }, index) => {
    lines.push('    {"style":' + JSON.stringify(style) + ',"mode":' + JSON.stringify(mode) + ',"orientation":' + JSON.stringify(orientation) + ',"intrinsic":' + JSON.stringify(intrinsic) + ',"groups":[')
    groups.forEach((group, row) => lines.push('      ' + JSON.stringify(group) + (row < groups.length - 1 ? ',' : '')))
    lines.push('    ],"responsive":[')
    responsive.forEach(({ width, intrinsic, groups }, viewport) => {
      lines.push('      {"width":' + width + ',"intrinsic":' + JSON.stringify(intrinsic) + ',"groups":[')
      groups.forEach((group, row) => lines.push('        ' + JSON.stringify(group) + (row < groups.length - 1 ? ',' : '')))
      lines.push('      ]}' + (viewport < responsive.length - 1 ? ',' : ''))
    })
    lines.push('    ]}' + (index < profiles.length - 1 ? ',' : ''))
  })
  lines.push('  ]', '}', '')
  await fs.writeFile(path.resolve(root, "../tests/fixtures/button-group-input-group-browser.json"), lines.join("\n"))
  console.log("ButtonGroup InputGroup:", profiles.length, "profiles,", profiles.length * 15, "browser groups across three window widths")
} finally {
  await browser?.close()
  await server.close()
}
