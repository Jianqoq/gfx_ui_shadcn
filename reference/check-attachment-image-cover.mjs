import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const out = path.resolve(root, "../artifacts/attachment-images")
const entry = "attachment.html"
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-images"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4251, strictPort: true },
})

function stripes(horizontal, center = "#178647") {
  const size = horizontal ? [120, 40] : [40, 120]
  const pattern = ["#e02025", center, "#284ad0"].map((color, i) => {
    const [x, y] = horizontal ? [40 * i, 0] : [0, 40 * i]
    return '<rect x="' + x + '" y="' + y + '" width="40" height="40" fill="' + color + '"/>'
  }).join("")
  return '<svg xmlns="http://www.w3.org/2000/svg" width="' + size[0] +
    '" height="' + size[1] + '">' + pattern + '</svg>'
}

async function setSource(image, svg) {
  await image.evaluate(async (node, input) => {
    node.src = "data:image/svg+xml," + encodeURIComponent(input)
    await node.decode()
  }, svg)
}

async function snapshot(media) {
  return media.evaluate(element => {
    const child = element.querySelector("img")
    const [a, b] = [element, child].map(el => {
      const bounds = el.getBoundingClientRect()
      return [bounds.width, bounds.height]
    })
    const style = getComputedStyle(child)
    return {
      media: a, image: b, natural: [child.naturalWidth, child.naturalHeight],
      complete: child.complete, fit: style.objectFit, position: style.objectPosition,
      opacity: Number(getComputedStyle(element).opacity), alt: child.alt,
    }
  })
}

async function pixels(page, frame) {
  return page.evaluate(async png => {
    const bytes = Uint8Array.from(atob(png), ch => ch.charCodeAt(0))
    const picture = await createImageBitmap(new Blob([bytes], { type: "image/png" }))
    const canvas = new OffscreenCanvas(picture.width, picture.height)
    const context = canvas.getContext("2d")
    context.drawImage(picture, 0, 0)
    return [1, 2, 3].flatMap(x => [1, 2, 3].map(y =>
      Array.from(context.getImageData(
        Math.floor(picture.width * x / 4), Math.floor(picture.height * y / 4), 1, 1,
      ).data)
    ))
  }, frame.toString("base64"))
}

async function run(page, style, mode) {
  await page.goto("http://127.0.0.1:4251/" + entry + "?style=" + style + "&mode=" + mode)
  const media = page.getByTestId("image-media")
  const image = media.locator("img")
  await image.evaluate(node => node.decode())
  await assertVisibleImage(media, "Blue attachment")
  const width = (await snapshot(media)).media[0]

  for (const horizontal of [true, false]) {
    await setSource(image, stripes(horizontal))
    const state = await snapshot(media)
    assert.deepEqual(state.natural, horizontal ? [120, 40] : [40, 120])
    assert.deepEqual(state.media, [width, width])
    assert.deepEqual(state.image, [width, width])
    assert.equal(state.fit, "cover")
    assert.equal(state.position, "50% 50%")
    assert.equal(state.opacity, 1)
    const name = horizontal ? "landscape" : "portrait"
    const frame = await media.screenshot({ path: path.join(out, style + "-" + mode + "-" + name + ".png") })
    const samples = await pixels(page, frame)
    assert.deepEqual(samples, Array(9).fill([23, 134, 71, 255]))
  }

  await page.evaluate(() => window.attachmentCommand("state:uploading"))
  await page.getByTestId("image").waitFor({ state: "visible" })
  assert.equal((await snapshot(media)).opacity, 0.6)
  const visible = await media.screenshot({ path: path.join(out, style + "-" + mode + "-uploading.png") })
  const visiblePixels = await pixels(page, visible)

  let release
  const canRespond = new Promise(resolve => { release = resolve })
  let requested
  const didRequest = new Promise(resolve => { requested = resolve })
  await page.route("**/attachment-delayed-svg", async route => {
    requested()
    await canRespond
    await route.fulfill({ contentType: "image/svg+xml", body: stripes(true, "#2563eb") })
  })
  await image.evaluate(node => { node.src = "/attachment-delayed-svg" })
  await didRequest
  try {
    const pending = await snapshot(media)
    assert.equal(pending.complete, false)
    assert.deepEqual(pending.image, [width, width])
    assert.deepEqual(pending.natural, [0, 0])
    const pendingFrame = await media.screenshot({ path: path.join(out, style + "-" + mode + "-replacing.png") })
    assert.deepEqual(await pixels(page, pendingFrame), visiblePixels)
  } finally {
    release()
  }
  await image.evaluate(node => node.decode())
  assert.deepEqual((await snapshot(media)).natural, [120, 40])
  const newFrame = await media.screenshot({ path: path.join(out, style + "-" + mode + "-new-ready.png") })
  const newPixels = await pixels(page, newFrame)
  assert.notDeepEqual(newPixels, visiblePixels)

  const failed = await image.evaluate(async node => {
    node.src = "data:image/svg+xml,invalid"
    try {
      await node.decode()
      return false
    } catch (error) {
      return error.name === "EncodingError"
    }
  })
  assert.equal(failed, true)
  const error = await snapshot(media)
  assert.equal(error.complete, true)
  assert.deepEqual(error.natural, [0, 0])
  assert.deepEqual(error.media, [width, width])
  assert.deepEqual(error.image, [width, width])
  assert.equal(error.alt, "Blue attachment")
  await assertVisibleImage(media, "Blue attachment")
  const errorFrame = await media.screenshot({ path: path.join(out, style + "-" + mode + "-error.png") })
  await image.evaluate(node => { node.alt = "" })
  assert.equal(await media.getByRole("img").count(), 0)
  await media.screenshot({ path: path.join(out, style + "-" + mode + "-error-empty-alt.png") })

  const retryPath = "/attachment-delayed-retry-svg"
  let releaseRetry
  const canRespondRetry = new Promise(resolve => { releaseRetry = resolve })
  let requestedRetry
  const didRequestRetry = new Promise(resolve => { requestedRetry = resolve })
  await page.route("**" + retryPath, async route => {
    requestedRetry()
    await canRespondRetry
    await route.fulfill({ contentType: "image/svg+xml", body: stripes(false) })
  })
  const sameImage = await image.elementHandle()
  await sameImage.evaluate((node, src) => {
    node.alt = "Blue attachment"
    node.src = src
  }, retryPath)
  await didRequestRetry
  let retryFrame
  try {
    const pending = await snapshot(media)
    assert.equal(pending.complete, false)
    assert.deepEqual(pending.image, [width, width])
    assert.deepEqual(pending.natural, [0, 0])
    await assertVisibleImage(media, "Blue attachment")
    retryFrame = await media.screenshot({ path: path.join(out, style + "-" + mode + "-retrying.png") })
  } finally {
    releaseRetry()
  }
  await sameImage.evaluate(node => node.decode())
  assert.deepEqual((await snapshot(media)).natural, [40, 120])

  const firstPath = "/attachment-delayed-first-svg"
  let releaseFirst
  const canRespondFirst = new Promise(resolve => { releaseFirst = resolve })
  let requestedFirst
  const didRequestFirst = new Promise(resolve => { requestedFirst = resolve })
  await page.route("**" + firstPath, async route => {
    requestedFirst()
    await canRespondFirst
    await route.fulfill({ contentType: "image/svg+xml", body: stripes(false) })
  })
  await media.evaluate((node, src) => {
    const pending = document.createElement("img")
    pending.alt = "Blue attachment"
    pending.src = src
    node.querySelector("img").replaceWith(pending)
  }, firstPath)
  await didRequestFirst
  try {
    const pending = await snapshot(media)
    assert.equal(pending.complete, false)
    assert.deepEqual(pending.image, [width, width])
    assert.deepEqual(pending.natural, [0, 0])
    await assertVisibleImage(media, "Blue attachment")
    const firstFrame = await media.screenshot({ path: path.join(out, style + "-" + mode + "-first-pending.png") })
    const blank = await pixels(page, firstFrame)
    assert.notDeepEqual(blank, visiblePixels)
    assert.notDeepEqual(blank, newPixels)
    assert.deepEqual(await pixels(page, errorFrame), blank)
    assert.deepEqual(retryFrame, firstFrame, "retry should clear the previous failed placeholder")
  } finally {
    releaseFirst()
  }
  await image.evaluate(node => node.decode())
  console.log(style, mode, "center cover, pending layout, decode error and alt matched")
}

async function assertVisibleImage(media, name) {
  assert.equal(await media.getByRole("img", { name, exact: true }).count(), 1)
}

await fs.mkdir(out, { recursive: true })
await server.listen()
let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const page = await browser.newPage({ viewport: { width: 900, height: 900 }, reducedMotion: "reduce" })
      try {
        await run(page, style, mode)
      } finally {
        await page.close()
      }
    }
  }
} finally {
  await browser?.close()
  await server.close()
}
