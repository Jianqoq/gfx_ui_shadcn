import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "attachment.html"
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-group-focus"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4249, strictPort: true },
})
await server.listen()

async function pixels(page, box) {
  const png = await page.screenshot()
  return page.evaluate(async ({ png, box }) => {
    const image = new Image()
    image.src = "data:image/png;base64," + png
    await image.decode()
    const target = document.createElement("canvas")
    target.width = image.width
    target.height = image.height
    const canvas = target.getContext("2d")
    canvas.drawImage(image, 0, 0)
    const x = Math.round(box.x)
    const y = Math.round(box.y)
    const middle = x + Math.floor(box.width / 2)
    const end = x + Math.floor(box.width) - 3
    const bottom = Math.round(box.y + box.height)
    return [[middle, y - 1], [middle, y], [middle, y + 1], [middle, bottom - 1],
      [middle, bottom], [x, y + 8], [x + 15, y], [end, y]].map(([x, y]) =>
      Array.from(canvas.getImageData(x, y, 1, 1).data.slice(0, 3)))
  }, { png: png.toString("base64"), box })
}

let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 900, height: 900 }, reducedMotion: "reduce" })
    await page.goto("http://127.0.0.1:4249/" + entry + "?style=" + style + "&mode=" + mode)
    const group = page.getByTestId("group")
    await group.waitFor()
    await group.evaluate(element => {
      const before = document.createElement("button")
      before.id = "group-focus-before"
      before.textContent = "Before"
      Object.assign(before.style, { position: "absolute", left: 0, top: 0 })
      element.before(before)
    })
    const before = page.locator("#group-focus-before")
    await before.focus()
    const box = await group.boundingBox()
    const blurred = await pixels(page, box)
    await page.keyboard.press("Tab")
    assert.equal(await group.evaluate(el => el.matches(":focus-visible")), true)
    const focused = await pixels(page, box)
    const ring = mode === "dark" ? 63 : 208
    for (const i of [1, 3, 5, 6]) {
      assert.deepEqual(focused[i], [ring, ring, ring], JSON.stringify({box, i, blurred, focused}))
      assert.notDeepEqual(blurred[i], focused[i])
    }
    for (const i of [0, 2, 4]) assert.deepEqual(focused[i], blurred[i])
    assert.ok(Math.abs(focused[7][0] - blurred[7][0]) < Math.abs(ring - blurred[7][0]) / 3)
    await before.click()
    await group.evaluate(el => el.focus())
    assert.equal(await group.evaluate(el => el.matches(":focus-visible")), false)
    await before.focus()
    await group.evaluate(el => {
      const button = document.createElement("button")
      button.id = "group-focus-child"
      button.textContent = "Child"
      el.firstElementChild.append(button)
    })
    await page.keyboard.press("Tab")
    assert.equal(await page.evaluate(() => document.activeElement.id), "group-focus-child")
    assert.equal(await group.evaluate(el => el.matches(":focus-visible")), false)
    console.log(style, mode, "viewport outline and focus transfer matched")
    await page.close()
  }
} finally {
  await browser?.close()
  await server.close()
}
