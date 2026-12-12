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
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["button-content.html"] },
  server: { host: "127.0.0.1", port: 4331, strictPort: true },
})
const ids = ["plain", "leading", "trailing", "nested", "explicit", "rtl", "square", "live", "custom", "link"]
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 450, height: 500 } })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    await page.goto("http://127.0.0.1:4331/button-content.html?" + new URLSearchParams({ style, mode }))
    await page.getByTestId("plain").waitFor()
    await page.addStyleTag({ content: "* { transition-duration: 0s !important; }" })
    await page.evaluate(() => document.fonts.ready)
    const read = id => page.getByTestId(id).evaluate(root => {
      const dimensions = node => {
        const { x, y, width, height } = node.getBoundingClientRect()
        return [x, y, width, height]
      }
      const part = name => {
        const node = root.querySelector(`[data-testid=${name}]`)
        return node ? dimensions(node) : null
      }
      const css = getComputedStyle(root)
      const icon = root.querySelector("svg")
      const iconFill = icon ? (() => {
        const canvas = document.createElement("canvas")
        const pixel = canvas.getContext("2d")
        const pathStyle = getComputedStyle(icon.querySelector("path"))
        pixel.fillStyle = pathStyle.fill.toLowerCase() === "currentcolor" ? pathStyle.color : pathStyle.fill
        pixel.fillRect(0, 0, 1, 1)
        return Array.from(pixel.getImageData(0, 0, 1, 1).data)
      })() : null
      return {
        root: dimensions(root), label: part("label"), icon: part("icon"), nested: part("nested-wrap"),
        padding: [parseFloat(css.paddingLeft), parseFloat(css.paddingRight)],
        font: [parseFloat(css.fontSize), parseFloat(css.lineHeight), Number(css.fontWeight)],
        iconPointerEvents: icon ? getComputedStyle(icon).pointerEvents : null,
        iconFill,
        tag: root.tagName,
      }
    })
    const initial = Object.fromEntries(await Promise.all(ids.map(async id => [id, await read(id)])))
    await fs.mkdir(path.join(repo, "artifacts"), { recursive: true })
    await page.screenshot({ path: path.join(repo, "artifacts", `browser-button-content-${style}-${mode}.png`) })
    const live = []
    for (const edge of ["start", "end"]) {
      await page.getByTestId(edge).evaluate(node => node.click())
      live.push({ edge, ...await read("live") })
    }
    const custom = page.getByTestId("custom")
    const count = async () => Number(await page.getByTestId("count").textContent())
    const childClicks = async () => Number(await page.getByTestId("child-clicks").textContent())
    const pointer = {}
    for (const id of ["plain", "custom"]) {
      const label = page.getByTestId(id).getByTestId("label")
      const position = await label.boundingBox()
      const offset = async () => (await label.boundingBox()).y - position.y
      await page.mouse.move(position.x + position.width / 2, position.y + position.height / 2)
      await page.mouse.down()
      const pressed = await offset()
      await page.mouse.move(410, 410)
      const outside = await offset()
      await page.mouse.up()
      const released = await offset()
      assert.deepEqual([pressed, outside, released, await childClicks(), await count()], [1, 1, 0, 0, 0])
      await page.mouse.move(position.x + position.width / 2, position.y + position.height / 2)
      await page.mouse.down()
      await page.getByTestId(id === "plain" ? "custom" : "plain").focus()
      const focusTransferred = await offset()
      await page.mouse.move(410, 410)
      await page.mouse.up()
      assert.equal(focusTransferred, id === "plain" ? 0 : 1)
      assert.equal(await offset(), 0)
      pointer[id] = { pressed, outside, released, focusTransferred }
    }
    await page.getByTestId("stop-click").evaluate(node => node.click())
    await custom.getByTestId("label").click()
    const stopped = { child: await childClicks(), parent: await count() }
    assert.deepEqual(stopped, { child: 1, parent: 0 })
    await page.getByTestId("stop-click").evaluate(node => node.click())
    await custom.getByTestId("label").click()
    const click = await count()
    await custom.focus()
    await page.keyboard.down("Space")
    const down = await count()
    await page.keyboard.up("Space")
    const up = await count()
    const position = await custom.getByTestId("label").boundingBox()
    await page.mouse.move(position.x + position.width / 2, position.y + position.height / 2)
    await page.mouse.down()
    await page.getByTestId("disable").evaluate(node => node.click())
    const disabledHeld = (await custom.getByTestId("label").boundingBox()).y - position.y
    assert.equal(disabledHeld, 1)
    await page.mouse.move(410, 410)
    await page.mouse.up()
    assert.equal((await custom.getByTestId("label").boundingBox()).y, position.y)
    await custom.focus()
    await page.keyboard.press("Space")
    const disabled = await count()
    const focused = await custom.evaluate(node => document.activeElement === node)
    assert.deepEqual([click, down, up, disabled, focused], [1, 1, 2, 2, true])
    const anchor = page.getByTestId("link")
    const edgePixel = async (x, y) => {
      const pixel = await page.screenshot({ clip: { x, y, width: 1, height: 1 } })
      return page.evaluate(async bytes => {
        const bitmap = await createImageBitmap(new Blob([Uint8Array.from(bytes)], { type: "image/png" }))
        const canvas = new OffscreenCanvas(1, 1)
        const ctx = canvas.getContext("2d")
        ctx.drawImage(bitmap, 0, 0)
        return Array.from(ctx.getImageData(0, 0, 1, 1).data)
      }, [...pixel])
    }
    const box = await anchor.boundingBox()
    const middleX = Math.floor(box.x + box.width / 2)
    const middleY = Math.floor(box.y + box.height / 2)
    const top = Math.floor(box.y)
    const idleBorder = {
      top: await edgePixel(middleX, top),
      right: await edgePixel(Math.ceil(box.x + box.width) - 1, middleY),
      bottom: await edgePixel(middleX, Math.ceil(box.y + box.height) - 1),
      left: await edgePixel(Math.floor(box.x), middleY),
    }
    const idleOuterShadow = await edgePixel(middleX, top - 1)
    const anchorState = () => anchor.evaluate(node => ({
      role: node.getAttribute("role"),
      href: node.getAttribute("href"),
      slot: node.getAttribute("data-slot"),
      tabIndex: node.tabIndex,
      focusVisible: node.matches(":focus-visible"),
      focused: document.activeElement === node,
      cursor: getComputedStyle(node).cursor,
      hash: location.hash,
      clicks: Number(document.querySelector("[data-testid=link-clicks]").textContent),
      translate: getComputedStyle(node).translate,
    }))
    await page.keyboard.press("Tab")
    const tab = await anchorState()
    const focusedBorder = await edgePixel(middleX, top)
    await page.keyboard.down("Space")
    const spaceDown = await anchorState()
    await page.keyboard.up("Space")
    const spaceUp = await anchorState()
    await page.keyboard.down("Enter")
    const enterDown = await anchorState()
    await page.keyboard.up("Enter")
    const enterUp = await anchorState()
    await page.evaluate(() => history.replaceState(null, "", location.pathname + location.search))
    const { x, y, width, height } = await anchor.boundingBox()
    await page.mouse.move(x + width / 2, y + height / 2)
    await page.mouse.down()
    const pointerDown = await anchorState()
    await page.mouse.up()
    const pointerUp = await anchorState()
    assert.deepEqual([tab.role, tab.href, tab.slot, tab.tabIndex, tab.focusVisible, tab.focused, tab.cursor],
      [null, "#destination", null, 0, true, true, "pointer"])
    assert.deepEqual([spaceDown.clicks, spaceUp.clicks, enterDown.clicks, enterUp.clicks,
      pointerDown.clicks, pointerUp.clicks], [0, 0, 1, 1, 1, 2])
    assert.deepEqual([spaceUp.hash, enterDown.hash, pointerDown.hash, pointerUp.hash],
      ["", "#destination", "", "#destination"])
    assert.deepEqual([spaceDown.translate, enterDown.translate, pointerDown.translate, pointerUp.translate],
      ["none", "none", "0px 1px", "none"])
    await page.mouse.move(x + width / 2, y + height / 2)
    await page.mouse.down()
    await page.getByTestId("plain").focus()
    const blur = await anchorState()
    await page.mouse.move(410, 410)
    const outside = await anchorState()
    await page.mouse.up()
    const releasedOutside = await anchorState()
    assert.deepEqual([blur.translate, outside.translate, releasedOutside.translate],
      ["0px 1px", "0px 1px", "none"])
    assert.deepEqual([blur.focused, outside.clicks, releasedOutside.clicks], [false, 2, 2])
    // A buttonVariants anchor keeps link defaults. A canceled click is still
    // observable, but must leave the document at the original destination.
    const navigation = []
    for (const gesture of ["Enter", "click"]) {
      await anchor.focus()
      await anchor.evaluate(node => {
        history.replaceState(null, "", location.pathname + location.search)
        node.addEventListener("click", event => event.preventDefault(), { once: true })
      })
      for (const prevented of [true, false]) {
        if (gesture === "Enter") await page.keyboard.press(gesture)
        else await anchor.click()
        const { clicks, hash } = await anchorState()
        assert.equal(clicks, navigation.length + 3)
        assert.equal(hash, prevented ? "" : "#destination")
        navigation.push({ gesture, prevented, hash })
      }
    }
    assert.deepEqual(errors, [])
    const link = { tab, spaceDown, spaceUp, enterDown, enterUp, pointerDown, pointerUp,
      blur, outside, releasedOutside, idleBorder, focusedBorder, idleOuterShadow, navigation }
    reports.push({ style, mode, initial, live, pointer, stopped, link, keys: { click, down, up, disabled, focused, disabledHeld } })
    await page.close()
  }
  const files = [
    "upstream/base/button.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/node_modules/@base-ui/react/internals/use-button/useButton.mjs",
    "reference/capture-button-content.mjs", "reference/button-content.html", "reference/button-content.tsx",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/button-content-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + "\n")
  console.log(`${reports.length} official Button content scenes captured`)
} finally {
  await browser?.close()
  await server.close()
}
