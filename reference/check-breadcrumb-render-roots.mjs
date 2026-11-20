import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.resolve(root, "../artifacts")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-breadcrumb-render-roots"),
  optimizeDeps: { entries: [path.join(root, "breadcrumb-render-roots.html")] },
  server: { port: 4318, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 260, height: 105 } })
  const profiles = []
  const capture = process.argv.includes("--capture")
  if (capture) await fs.mkdir(artifacts, { recursive: true })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto("http://127.0.0.1:4318/breadcrumb-render-roots.html?" + new URLSearchParams({ style, mode }))
    const anchor = page.getByRole("link", { name: "Open link" })
    const button = page.getByRole("button", { name: "Open button" })
    const span = page.locator('[data-probe="span"]')
    await button.waitFor()
    const read = () => page.evaluate(() => {
      const ctx = new OffscreenCanvas(1, 1).getContext("2d")
      const color = element => {
        ctx.clearRect(0, 0, 1, 1)
        ctx.fillStyle = getComputedStyle(element).color
        ctx.fillRect(0, 0, 1, 1)
        return Array.from(ctx.getImageData(0, 0, 1, 1).data)
      }
      return Array.from(document.querySelectorAll("[data-probe]"), node => ({
        id: node.dataset.probe, tag: node.localName, slot: node.getAttribute("data-slot"),
        tone: node.getAttribute("data-tone"), kept: node.getAttribute("data-kept"),
        color: color(node.querySelector("svg")), tab: node.tabIndex,
        size: [node.getBoundingClientRect().width, node.getBoundingClientRect().height],
        duration: getComputedStyle(node).transitionDuration,
        ownChild: node.querySelector("svg") !== null && node.textContent.trim() === "",
      }))
    })
    const idle = await read()
    assert.deepEqual(idle.map(row => row.tag), ["a", "button", "span"])
    assert.deepEqual(idle.map(row => row.slot), ["breadcrumb-link", "rendered", "breadcrumb-link"])
    assert.deepEqual(idle.map(row => row.tab), [0, 0, -1])
    for (const row of idle) {
      assert.deepEqual(row.size, [24, 24])
      assert.deepEqual(row.color, [180, 35, 24, 255])
      assert.equal(row.ownChild, true)
      assert.equal(row.duration, "0.15s")
    }
    assert.equal(idle[1].tone, "rendered")
    assert.equal(idle[1].kept, "base")
    const prefix = path.join(artifacts, "browser-breadcrumb-render-roots-" + style + "-" + mode)
    if (capture) await page.screenshot({ path: prefix + ".png" })

    const hover = []
    for (const [index, part] of [anchor, button, span].entries()) {
      await part.hover()
      await page.waitForFunction(index => {
        const node = document.querySelectorAll("[data-probe]")[index]
        const reference = document.createElement("span")
        reference.style.color = "var(--foreground)"
        node.append(reference)
        const settled = getComputedStyle(node).color === getComputedStyle(reference).color
        reference.remove()
        return settled
      }, index)
      hover.push((await read())[index].color)
      if (capture && index === 2) await page.screenshot({ path: prefix + "-span.png" })
    }
    assert.deepEqual(hover[0], hover[1])
    assert.deepEqual(hover[1], hover[2])

    const tones = []
    for (const phase of ["updated", "removed", "initial"]) {
      await page.evaluate(phase => window.dispatchEvent(new CustomEvent("breadcrumb-render-phase", { detail: phase })), phase)
      await page.locator("main[data-phase=" + phase + "]").waitFor()
      tones.push((await read())[1].tone)
    }

    await anchor.click()
    await anchor.press("Space")
    await anchor.press("Enter")
    await button.click()
    await button.press("Enter")
    await button.press("Space")
    await span.click()
    const activations = (await page.locator("main").getAttribute("data-activations")).split(",").map(Number)
    assert.deepEqual(activations, [2, 3])

    // Disabled HTML controls keep CSS hover. Native click, keyboard focus and activation stay gated.
    const setPhase = async phase => {
      await page.evaluate(phase => window.dispatchEvent(new CustomEvent("breadcrumb-render-phase", { detail: phase })), phase)
      await page.locator("main[data-phase=" + phase + "]").waitFor()
    }
    const waitButtonColor = expected => page.waitForFunction(expected => {
      const icon = document.querySelector('[data-probe="button"] svg')
      const ctx = new OffscreenCanvas(1, 1).getContext("2d")
      ctx.fillStyle = getComputedStyle(icon).color
      ctx.fillRect(0, 0, 1, 1)
      return ctx.getImageData(0, 0, 1, 1).data.every((value, index) => value === expected[index])
    }, expected)
    const identity = await button.elementHandle()
    const bounds = await button.boundingBox()
    const point = [bounds.x + bounds.width / 2, bounds.y + bounds.height / 2]
    await button.hover()
    await waitButtonColor(hover[1])
    await setPhase("disabled")
    assert.equal(await button.isDisabled(), true)
    await waitButtonColor(hover[1])
    const stationary = (await read())[1].color
    await page.mouse.click(...point)
    await anchor.focus()
    await page.keyboard.press("Tab")
    assert.equal(await button.evaluate(node => node === document.activeElement), false)
    await page.keyboard.press("Enter")
    await page.keyboard.press("Space")
    assert.equal(await page.locator("main").getAttribute("data-activations"), activations.join(","))
    if (capture) await page.screenshot({ path: prefix + "-disabled.png" })

    await page.mouse.move(226, 102)
    await waitButtonColor(idle[1].color)
    const idleDisabled = (await read())[1].color
    await page.mouse.move(...point)
    await waitButtonColor(hover[1])
    const entered = (await read())[1].color
    await setPhase("restored")
    assert.equal(await button.isDisabled(), false)
    await waitButtonColor(hover[1])
    const restored = (await read())[1].color
    assert.equal(await button.evaluate((node, previous) => node === previous, identity), true)

    await button.click()
    await button.press("Enter")
    await button.press("Space")
    const replaced = Number(await page.locator("main").getAttribute("data-replacement-actions"))
    assert.equal(replaced, 3)
    assert.equal(await page.locator("main").getAttribute("data-activations"), activations.join(","))
    await page.mouse.move(226, 102)
    await waitButtonColor([23, 120, 53, 255])
    const restoredIdle = (await read())[1].color
    assert.equal(await button.evaluate(node => getComputedStyle(node).fontSize), "18px")
    if (capture) await page.screenshot({ path: prefix + "-rebound.png" })
    const lifecycle = { stationary, idle: idleDisabled, entered, restored, replaced, restoredIdle }
    profiles.push({ style, mode, idle, hover, tones, activations, lifecycle })
    console.log(style, mode, "root metadata, animated hover, precedence and input", JSON.stringify(tones))
  }
  const sources = {}
  for (const name of ["base/breadcrumb.tsx", "styles/nova.css", "styles/vega.css"]) {
    const relative = "upstream/" + name
    sources[relative] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", relative))).digest("hex")
  }
  await fs.writeFile(path.resolve(root, "../tests/fixtures/breadcrumb-render-roots-browser.json"), JSON.stringify({ sources, profiles }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
