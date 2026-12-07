import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const output = path.join(root, "../artifacts/avatar-loading")
const port = 4388
const origin = `http://127.0.0.1:${port}`
const portrait = await fs.readFile(path.join(root, "../assets/avatar-portrait.png"))
const requests = []
const held = new Map()
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(output, ".vite"),
  optimizeDeps: { entries: [path.join(root, "avatar-loading.html")] },
  server: { port, strictPort: true },
  plugins: [{
    name: "avatar-lifecycle-assets",
    configureServer(vite) {
      vite.middlewares.use("/avatar-lifecycle", (request, response) => {
        const name = request.url
        requests.push({ name, origin: request.headers.origin ?? null })
        if (name === "/missing.png") {
          response.statusCode = 404
          response.end()
          return
        }
        const complete = () => {
          response.setHeader("Content-Type", "image/png")
          response.setHeader("Cache-Control", "public, max-age=3600")
          response.setHeader("Access-Control-Allow-Origin", "*")
          response.end(portrait)
        }
        if (name === "/held.png") {
          held.set(name, complete)
        } else {
          complete()
        }
      })
    },
  }],
})
const orderedEvents = page => page.evaluate(() => window.avatarEvents())
const configure = (page, props) => page.evaluate(next => window.updateAvatar(next), props)
const waitStatus = (page, status) =>
  page.waitForFunction(next => window.avatarEvents().at(-1) === next, status)
const waitTwoFrames = page =>
  page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))

const readyImage = (page, url) => page.evaluate(async src => {
  const image = new Image()
  image.src = src
  await image.decode()
}, url)

async function verify(page, style, mode) {
  await page.goto(`${origin}/avatar-loading.html?style=${style}&mode=${mode}`)
  const image = page.getByTestId("image")
  const fallback = page.getByTestId("fallback")
  await fallback.waitFor()
  const initials = page.getByTestId("initials")
  const detail = page.getByTestId("fallback-detail")
  const firstFallback = await fallback.elementHandle()
  const firstInitials = await initials.elementHandle()
  try {
    await configure(page, { initials: "CD", showFallbackDetail: true })
    await detail.waitFor()
    assert.equal(await initials.textContent(), "CD")
    assert.equal(await detail.getAttribute("aria-label"), "Status indicator")
    assert.ok(await initials.evaluate((node, original) => node === original, firstInitials))
    await configure(page, { initials: "AL", showFallbackDetail: false })
    await detail.waitFor({ state: "detached" })
    assert.ok(await fallback.evaluate((node, original) => node === original, firstFallback))
  } finally {
    await firstInitials.dispose()
    await firstFallback.dispose()
  }

  const initial = await page.evaluate(() => {
    window.updateAvatar({ key: "replace-delay", delay: 0 })
    const zero = Boolean(document.querySelector("[data-testid=fallback]"))
    window.updateAvatar({ delay: 10_000 })
    return { zero, replacement: Boolean(document.querySelector("[data-testid=fallback]")) }
  })
  assert.deepEqual(initial, { zero: false, replacement: false })
  await waitTwoFrames(page)
  assert.equal(await fallback.count(), 0, "the superseded zero timer must not reveal fallback")
  await configure(page, { delay: undefined })
  await fallback.waitFor()
  const retained = await fallback.elementHandle()
  await configure(page, { delay: 10_000 })
  assert.ok(await fallback.evaluate((node, original) => node === original, retained))
  await retained.dispose()

  const beforeDeadline = await page.evaluate(() => {
    window.updateAvatar({ key: "ordinary-delay", delay: 180 })
    return Boolean(document.querySelector("[data-testid=fallback]"))
  })
  assert.equal(beforeDeadline, false)
  await fallback.waitFor()

  await configure(page, { showImage: true })
  await waitStatus(page, "error")
  await configure(page, { src: `${origin}/avatar-lifecycle/held.png` })
  await waitStatus(page, "loading")
  for (let attempt = 0; attempt < 200 && !held.has("/held.png"); attempt++) {
    await new Promise(resolve => setTimeout(resolve, 10))
  }
  assert.ok(held.has("/held.png"), "the held image request must have started")
  await configure(page, { src: `${origin}/avatar-lifecycle/missing.png` })
  await waitStatus(page, "error")
  held.get("/held.png")()
  held.delete("/held.png")
  await waitTwoFrames(page)
  assert.deepEqual(await orderedEvents(page), ["error", "loading", "error"])
  assert.equal(await image.count(), 0)
  assert.equal(await fallback.count(), 1)

  const readyUrl = `${origin}/avatar-lifecycle/cached.png`
  await readyImage(page, readyUrl)
  await configure(page, { src: readyUrl })
  await image.waitFor()
  await fallback.waitFor({ state: "detached" })
  assert.deepEqual(await orderedEvents(page), ["error", "loading", "error", "loaded"])

  const requested = requests.length
  await configure(page, {
    src: undefined,
    srcSet: `http://localhost:${port}/avatar-lifecycle/srcset.png 1x`,
    crossOrigin: "anonymous",
  })
  await page.waitForFunction(() =>
    document.querySelector("[data-testid=image]")?.currentSrc.includes("/srcset.png"))
  await fallback.waitFor({ state: "detached" })
  const events = await orderedEvents(page)
  assert.deepEqual(events, ["error", "loading", "error", "loaded", "loading", "loaded"])
  assert.ok(requests.slice(requested).some(request =>
    request.name === "/srcset.png" && request.origin === origin))

  await configure(page, { showImage: false })
  await fallback.waitFor()
  await image.waitFor({ state: "detached" })
  assert.deepEqual(await orderedEvents(page), events)
  await configure(page, {
    side: "first",
    showImage: true,
    src: readyUrl,
    srcSet: undefined,
    crossOrigin: undefined,
  })
  await page.getByTestId("first").getByTestId("image").waitFor()
  await page.getByTestId("first-fallback").waitFor({ state: "detached" })
  await page.getByTestId("second-fallback").waitFor()
  await configure(page, { side: "second" })
  await page.getByTestId("second").getByTestId("image").waitFor()
  await page.getByTestId("second-fallback").waitFor({ state: "detached" })
  await page.getByTestId("first-fallback").waitFor()
  return { style, mode, events, liveFallbackRetained: true, zeroReplacementStayedHidden: true, cachedImageReachedNewOwner: true }
}

async function verifyMotion(page, style, mode) {
  await page.goto(`${origin}/avatar-loading.html?style=${style}&mode=${mode}&motion`)
  const accessibility = await page.context().newCDPSession(page)
  await accessibility.send("Accessibility.enable")
  async function semanticImage() {
    const { nodes } = await accessibility.send("Accessibility.getFullAXTree")
    const visible = nodes.filter(node => !node.ignored)
    return {
      portrait: visible.find(node => node.role?.value === "image" && node.name?.value === "Test portrait"),
      fallback: visible.some(node => node.role?.value === "StaticText" && node.name?.value === "AL"),
    }
  }
  const image = page.getByTestId("image")
  const fallback = page.getByTestId("fallback")
  const ending = page.locator("[data-testid=image][data-ending-style]")
  const readyUrl = `${origin}/avatar-lifecycle/motion-cached.png`
  await fallback.waitFor()
  await readyImage(page, readyUrl)
  await configure(page, { showImage: true, src: readyUrl })
  await page.waitForFunction(() => {
    const image = document.querySelector("[data-testid=image]")
    return image && !image.hasAttribute("data-starting-style") && getComputedStyle(image).opacity === "1"
  })
  const original = await image.elementHandle()
  const originalSemanticImage = await semanticImage()
  assert.ok(originalSemanticImage.portrait)
  assert.equal(originalSemanticImage.fallback, false)

  await configure(page, { src: `${origin}/avatar-lifecycle/held.png` })
  await ending.waitFor({ state: "attached" })
  await fallback.waitFor()
  const exit = await ending.evaluate((image, original) => ({
    sameImage: image === original && image.isConnected,
    duration: image.getAnimations()[0]?.effect?.getTiming().duration,
    imageWidth: image.getBoundingClientRect().width,
    fallbackWidth: document.querySelector("[data-testid=fallback]").getBoundingClientRect().width,
    fallbackInset: document.querySelector("[data-testid=fallback]").getBoundingClientRect().left
      - document.querySelector("[data-testid=avatar]").getBoundingClientRect().left,
  }), original)
  assert.equal(exit.sameImage, true)
  assert.equal(exit.duration, 800)
  assert.ok(exit.imageWidth > 0 && exit.fallbackWidth > 0)
  const exitingSemanticImage = await semanticImage()
  assert.equal(exitingSemanticImage.portrait?.nodeId, originalSemanticImage.portrait.nodeId)
  assert.equal(exitingSemanticImage.fallback, true)
  const reversal = await ending.evaluate(node => {
    const transition = node.getAnimations()[0]
    transition.pause()
    transition.currentTime = 400
    return { atMs: 400, opacity: Number(getComputedStyle(node).opacity) }
  })
  assert.equal(reversal.opacity, 0.5)
  await configure(page, { src: readyUrl })
  await waitStatus(page, "loaded")
  await ending.waitFor({ state: "detached" })
  await fallback.waitFor({ state: "detached" })
  assert.ok(await image.evaluate((node, original) => node === original, original))
  const resumedSemanticImage = await semanticImage()
  assert.equal(resumedSemanticImage.portrait?.nodeId, originalSemanticImage.portrait.nodeId)
  assert.equal(resumedSemanticImage.fallback, false)
  reversal.duration = await image.evaluate(node => node.getAnimations()[0]?.effect?.getTiming().duration)
  assert.equal(reversal.duration, reversal.atMs)
  await image.evaluate(node => Promise.all(node.getAnimations().map(animation => animation.finished)))

  await configure(page, { src: `${origin}/avatar-lifecycle/missing.png` })
  await ending.waitFor({ state: "attached" })
  await fallback.waitFor()
  await image.waitFor({ state: "detached" })
  const finalSemanticImage = await semanticImage()
  assert.equal(finalSemanticImage.portrait, undefined)
  assert.equal(finalSemanticImage.fallback, true)
  await accessibility.detach()
  await original.dispose()
  held.get("/held.png")?.()
  held.delete("/held.png")
  const events = await orderedEvents(page)
  assert.deepEqual(events, ["loaded", "loading", "loaded", "loading", "error"])
  return { style, mode, exit, reversal, events, retainedThroughReversal: true, accessibleThroughExit: true }
}

async function verifyScope(page, style, mode) {
  await page.goto(`${origin}/avatar-loading.html?style=${style}&mode=${mode}&scope=1`)
  const width = id => page.getByTestId(id).evaluate(node => node.getBoundingClientRect().width)
  const icon = page.getByTestId("direct-nested-icon")
  await icon.waitFor()
  const original = await icon.elementHandle()
  for (const kind of ["direct", "wrapped"]) {
    assert.equal(await width(kind + "-detached"), 16)
    assert.equal(await width(kind + "-detached-icon"), 16)
  }
  const rows = []
  for (const [outer, inner, badge, count, countIcon] of [
    ["default", "default", 10, 32, 16],
    ["default", "sm", 8, 24, 12],
    ["default", "lg", 12, 40, 20],
    ["sm", "default", 8, 24, 12],
    ["sm", "sm", 8, 24, 12],
    ["sm", "lg", 8, 24, 12],
    ["lg", "default", 12, 40, 20],
    ["lg", "sm", 8, 24, 12],
    ["lg", "lg", 12, 40, 20],
  ]) {
    await page.evaluate(([a, b]) => window.updateAvatarScope(a, b), [outer, inner])
    for (const kind of ["direct", "wrapped"]) {
      assert.equal(await width(kind + "-nested"), badge)
      assert.equal(await width(kind + "-count"), count)
    }
    assert.equal(await width("direct-nested-icon"), badge === 8 ? 0 : 8)
    assert.equal(await icon.evaluate(node => getComputedStyle(node).display === "none"), badge === 8)
    assert.equal(await width("wrapped-nested-icon"), 16)
    assert.equal(await width("direct-count-icon"), countIcon)
    assert.equal(await width("wrapped-count-icon"), 16)
    assert.ok(await icon.evaluate((node, previous) => node === previous, original))
    rows.push({ outer, inner, badge, count, countIcon })
  }
  await original.dispose()
  return { style, mode, detached: 16, rows }
}

async function verifyPortal(page, style, mode) {
  await page.goto(`${origin}/avatar-loading.html?style=${style}&mode=${mode}&portal=1`)
  const badge = page.getByTestId("portal-badge")
  const icon = page.getByTestId("portal-icon")
  const fallback = page.getByTestId("portal-fallback")
  await icon.waitFor()
  const originals = await Promise.all([badge, icon, fallback].map(node => node.elementHandle()))
  const width = node => node.evaluate(element => element.getBoundingClientRect().width)
  const rows = []
  try {
    for (const attached of [false, true, false]) {
      await page.evaluate(value => window.moveAvatarPortal(value), attached)
      const row = {
        attached,
        badge: await width(badge),
        icon: await width(icon),
        font: await fallback.evaluate(node => getComputedStyle(node).fontSize),
      }
      assert.deepEqual(row, {
        attached,
        badge: attached ? 8 : 16,
        icon: attached ? 0 : 16,
        font: attached ? "12px" : "14px",
      })
      for (const [index, node] of [badge, icon, fallback].entries()) {
        assert.ok(await node.evaluate((current, initial) => current === initial, originals[index]))
      }
      rows.push(row)
    }
    await page.evaluate(src => window.updateAvatarPortalImage(src), `${origin}/avatar-lifecycle/ready.png`)
    await page.getByTestId("portal-image").waitFor()
    await fallback.waitFor({ state: "detached" })
    assert.ok(await icon.evaluate((current, initial) => current === initial, originals[1]))
  } finally {
    await Promise.all(originals.map(handle => handle.dispose()))
  }
  return { style, mode, rows, loadedAcrossPortal: true }
}

async function verifyAuthoredRoots(page, style, mode) {
  await page.goto(`${origin}/avatar-loading.html?style=${style}&mode=${mode}&render`)
  const root = page.getByRole("button", { name: "Open profile" })
  const fallback = page.getByTestId("fallback")
  const image = page.getByTestId("image")
  const group = page.getByTestId("render-group")
  const count = page.getByTestId("render-count")
  await fallback.waitFor()
  assert.equal(await root.evaluate(node => node.tagName), "BUTTON")
  assert.equal(await root.evaluate(node => node.parentElement.dataset.testid), "render-group")
  assert.equal(await group.locator(":scope > *").count(), 3)
  assert.equal(await fallback.getAttribute("data-authored-part"), "fallback")
  assert.equal(await fallback.getAttribute("aria-label"), "Profile initials")
  assert.equal((await root.boundingBox()).width, 40)
  assert.equal((await page.getByTestId("render-sibling").boundingBox()).x - (await root.boundingBox()).x, 32)
  assert.equal((await count.boundingBox()).width, 40)
  await fs.mkdir(output, { recursive: true })
  const box = await root.boundingBox()
  const last = await count.boundingBox()
  const clip = { ...box, width: last.x + last.width - box.x }
  const capture = state => page.screenshot({
    path: path.join(output, `browser-authored-${style}-${mode}-${state}.png`),
    clip,
  })
  await capture("fallback")
  const originalRoot = await root.elementHandle()
  const originalFallback = await fallback.elementHandle()
  let originalImage
  try {
    await root.click()
    await root.press("Enter")
    assert.equal(await root.getAttribute("data-activations"), "2")
    await configure(page, { showImage: true, src: `${origin}/avatar-lifecycle/ready.png` })
    await image.waitFor()
    await fallback.waitFor({ state: "detached" })
    assert.equal(await image.getAttribute("data-authored-part"), "image")
    assert.equal(await image.getAttribute("draggable"), "false")
    assert.equal((await image.boundingBox()).width, 40)
    await capture("image")
    originalImage = await image.elementHandle()
    await configure(page, { alt: "Updated portrait" })
    assert.equal(await image.getAttribute("alt"), "Updated portrait")
    assert.ok(await image.evaluate((node, first) => node === first, originalImage))
    await configure(page, { showImage: false })
    await image.waitFor({ state: "detached" })
    await fallback.waitFor()
    assert.ok(await root.evaluate((node, first) => node === first, originalRoot))
    assert.ok(await fallback.evaluate((node, first) => node !== first, originalFallback))
  } finally {
    await Promise.all([originalRoot.dispose(), originalFallback.dispose(), originalImage?.dispose()])
  }
  return { style, mode, activations: 2, rootWidth: 40, siblingOffset: 32, fallbackRemounted: true }
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const profiles = []
  const motion = []
  const scope = []
  const portal = []
  const authored = []
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      const context = await browser.newContext()
      try {
        profiles.push(await verify(await context.newPage(), style, mode))
        scope.push(await verifyScope(await context.newPage(), style, mode))
        portal.push(await verifyPortal(await context.newPage(), style, mode))
        authored.push(await verifyAuthoredRoots(await context.newPage(), style, mode))
      } finally {
        await context.close()
      }
      const motionContext = await browser.newContext()
      try {
        motion.push(await verifyMotion(await motionContext.newPage(), style, mode))
      } finally {
        await motionContext.close()
      }
    }
  }
  await fs.mkdir(output, { recursive: true })
  await fs.writeFile(path.join(output, "browser-loading.json"),
    JSON.stringify({ browser: browser.version(), profiles, motion, scope, portal, authored }, null, 2) + "\n")
  console.log("Official Avatar: four profiles passed loading, image exit/reversal, authored roots, nested SVG and Portal scope checks")
} finally {
  await browser?.close()
  for (const complete of held.values()) complete()
  await server.close()
}
