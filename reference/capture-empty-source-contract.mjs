import assert from "node:assert/strict"
import {createHash} from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import {chromium} from "playwright-core"
import {createServer} from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const output = path.join(repo, "artifacts")
const port = 4238
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite-empty-contract"),
  server: {host: "127.0.0.1", port, strictPort: true},
})

const parts = {
  icon: "empty",
  "icon-header": "empty-header",
  "icon-media": "empty-icon",
  "icon-title": "empty-title",
  "icon-description": "empty-description",
  "icon-content": "empty-content",
}

async function capture(page, style, mode) {
  const errors = []
  page.on("pageerror", error => errors.push(error.message))
  await page.goto(`http://127.0.0.1:${port}/?scene=empties&style=${style}`, {waitUntil: "networkidle"})
  await page.getByTestId(`${mode}-icon-title`).waitFor()
  await page.evaluate(() => document.fonts.ready)
  const source = await page.evaluate(({mode, ids}) => {
    const part = name => document.querySelector(`[data-testid="${mode}-${name}"]`)
    const slots = Object.fromEntries(ids.map(name => [name, part(name).dataset.slot]))
    const surface = part("icon")
    const border = [getComputedStyle(surface).borderTopWidth, getComputedStyle(surface).borderTopStyle]
    surface.style.borderWidth = "1px"
    border.push(getComputedStyle(surface).borderTopWidth, getComputedStyle(surface).borderTopStyle)
    surface.style.removeProperty("border-width")
    const media = part("image-media")
    const variant = part("icon-media").dataset.variant
    const first = part("image-art")
    const second = document.createElement("span")
    second.style.cssText = "width:16px;height:20px;display:block"
    media.append(second)
    const directions = []
    for (const direction of ["ltr", "rtl", "ltr"]) {
      media.parentElement.dir = direction
      directions.push(first.getBoundingClientRect().x > second.getBoundingClientRect().x)
    }
    const lineHeights = {}
    for (const [key, name] of [["title", "icon-heading"], ["description", "icon-copy"], ["content", "icon-content"]]) {
      const child = name === "icon-content" ? document.createElement("span") : part(name)
      if (name === "icon-content") part(name).append(child)
      child.style.fontSize = "28px"
      child.textContent = "File"
      lineHeights[key] = parseFloat(getComputedStyle(child).lineHeight)
    }
    return {slots, variant, defaultVariant: media.dataset.variant, directions, lineHeights, border}
  }, {mode, ids: Object.keys(parts)})
  assert.deepEqual(source.slots, parts)
  assert.equal(source.variant, "icon")
  assert.equal(source.defaultVariant, "default")
  assert.deepEqual(source.directions, [false, true, false])
  assert.deepEqual(source.border, ["0px", "dashed", "1px", "dashed"])
  assert.equal(source.lineHeights.description, 45.5)
  assert.equal(source.lineHeights.content, 40)
  assert.ok(Math.abs(source.lineHeights.title - (style === "nova" ? 40 : 28 * 28 / 18)) < 0.001)

  await page.evaluate(mode => {
    const get = id => document.querySelector(`[data-testid="${mode}-${id}"]`)
    const descriptions = [get("icon-description"), get("image-description")]
    const section = descriptions[0].closest("section")
    Object.assign(section.style, {position: "fixed", left: "0", top: "0", width: "560px", height: "300px", display: "block", padding: "0"})
    section.style.setProperty("--primary", "rgb(37, 99, 235)")
    const counter = document.createElement("output")
    counter.dataset.testid = "contract-counter"
    counter.style.cssText = "position:absolute;left:24px;top:242px;font-size:12px"
    counter.value = "Ready"
    let clicks = 0
    const title = document.createElement("span")
    title.style.cssText = "position:absolute;left:24px;top:20px;font-size:18px;line-height:26px"
    title.textContent = "Empty description links"
    section.replaceChildren(title, ...descriptions, counter)
    document.body.replaceChildren(section)
    descriptions.forEach((description, i) => {
      description.style.cssText = `position:absolute;left:24px;top:${80 + 84 * i}px;width:320px;height:32px`
      const anchor = document.createElement("a")
      anchor.dataset.testid = i === 0 ? "contract-direct" : "contract-nested"
      anchor.href = i === 0 ? "#direct" : "#nested"
      anchor.textContent = "View details"
      anchor.style.cssText = "display:block;width:140px;height:24px"
      anchor.onclick = event => {
        event.preventDefault()
        counter.value = `${anchor.hash} · ${++clicks}`
      }
      const wrap = document.createElement("div")
      wrap.append(anchor)
      description.replaceChildren(i === 0 ? anchor : wrap)
    })
  }, mode)
  const direct = page.getByTestId("contract-direct")
  const nested = page.getByTestId("contract-nested")
  const status = page.getByTestId("contract-counter")
  const decoration = link => link.evaluate(n => {
    const css = getComputedStyle(n)
    return [css.textDecorationLine, css.textUnderlineOffset, css.color]
  })
  const frame = phase => page.screenshot({path: path.join(output, `browser-empty-links-${style}-${mode}-${phase}.png`), clip: {x: 0, y: 0, width: 560, height: 300}})
  await page.mouse.move(520, 280)
  const rest = await decoration(direct)
  const nestedRest = await decoration(nested)
  assert.deepEqual(rest.slice(0, 2), ["underline", "4px"])
  assert.equal(nestedRest[0], "none")
  await frame("idle")
  await direct.hover()
  const hover = await decoration(direct)
  assert.equal(hover[2], "rgb(37, 99, 235)")
  await frame("hover")
  await nested.hover()
  assert.deepEqual(await decoration(nested), nestedRest)
  await frame("nested")
  await direct.hover()
  await direct.evaluate(n => n.closest("section").style.setProperty("--primary", "rgb(0, 142, 88)"))
  assert.equal((await decoration(direct))[2], "rgb(0, 142, 88)")
  await frame("recolor")
  await direct.click()
  assert.equal(await status.textContent(), "#direct · 1")
  await page.keyboard.press("Space")
  assert.equal(await status.textContent(), "#direct · 1")
  await page.keyboard.press("Enter")
  assert.equal(await status.textContent(), "#direct · 2")
  await direct.evaluate(n => n.closest("section").append(n))
  assert.equal((await decoration(direct))[0], "none")
  assert.deepEqual(errors, [])
  return {...source, style, mode, pointer: true, spaceIgnored: true, enter: true, detached: true}
}

let browser
try {
  await fs.mkdir(output, {recursive: true})
  await server.listen()
  browser = await chromium.launch({executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe"})
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({viewport: {width: 1040, height: 1000}})
    profiles.push(await capture(page, style, mode))
    await page.close()
  }
  const files = ["upstream/base/empty.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/capture-empty-source-contract.mjs", "reference/generate.mjs", "reference/empties.tsx", "tests/fixtures/empty-cases.json"]
  const sources = Object.fromEntries(await Promise.all(files.map(async name =>
    [name, createHash("sha256").update(await fs.readFile(path.join(repo, name))).digest("hex")],
  )))
  const receipt = {browser: browser.version(), sources, profiles}
  await fs.writeFile(path.join(output, "empty-source-contract.json"), JSON.stringify(receipt, null, 2) + "\n")
  console.log(`Empty source composition: ${profiles.length} profiles passed`)
} finally {
  await browser?.close()
  await server.close()
}
