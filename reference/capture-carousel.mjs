import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const touchOnly = process.argv.includes("--touch")
const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const entry = path.join(root, "carousel-deps/node_modules/embla-carousel-react/esm/embla-carousel-react.esm.js")
await fs.access(entry).catch(() => { throw Error("Run npm ci --prefix reference/carousel-deps --legacy-peer-deps") })
const port = 4213
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-carousel"),
  resolve: { alias: { "embla-carousel-react": entry } },
  optimizeDeps: { entries: ["carousel.html"], include: ["react", "react-dom/client"] },
  server: { port, strictPort: true },
})
let browser
try {
  await server.listen()
  await fs.mkdir(artifacts, { recursive: true })
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const scenes = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const kinds = touchOnly ? ["horizontal", "vertical", "editable"] : ["horizontal", "grouped", "vertical", "rtl-loop", "one"]
    for (const kind of kinds) {
      const page = await browser.newPage({ viewport: { width: 560, height: 470 }, hasTouch: touchOnly })
      const failures = []
      page.on("pageerror", error => failures.push(error.message))
      try {
        const q = new URLSearchParams({ style, mode, case: kind })
        await page.goto("http://127.0.0.1:" + port + "/carousel.html?" + q)
        await page.evaluate(() => document.fonts.ready)
        await page.waitForFunction(() => window.carouselApi)
        const phases = touchOnly ? await exerciseTouch(page, kind) : await exercise(page, style, mode, kind)
        if (failures.length) throw Error(failures.join("\n"))
        scenes.push({ style, mode, kind, phases })
      } finally {
        await page.close()
      }
    }
  }
  await fs.writeFile(path.join(artifacts, touchOnly ? "browser-carousel-touch.json" : "browser-carousel.json"),
    JSON.stringify({ browser: browser.version(), scenes }, null, 2))
  console.log(scenes.length + " Carousel scenes, " + scenes.flatMap(s => s.phases).length + " states")
} finally {
  await browser?.close()
  await server.close()
}

async function exercise(page, style, mode, kind) {
  const phases = []
  const root = page.getByTestId("carousel")
  const previous = root.getByRole("button", { name: "Previous slide" })
  const next = root.getByRole("button", { name: "Next slide" })
  async function record(phase, screenshot = false) {
    await page.waitForFunction(() => window.carouselApi.internalEngine().scrollBody.settled())
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    const state = await page.evaluate(() => {
      const api = window.carouselApi
      const { options, offsetLocation } = api.internalEngine()
      const root = document.querySelector('[data-testid="carousel"]')
      const box = element => {
        const { x, y, width, height } = element.getBoundingClientRect()
        return { x, y, width, height }
      }
      const controls = ["previous", "next"].map(part => {
        const node = root.querySelector('[data-slot="carousel-' + part + '"]')
        return { part, box: box(node), disabled: node.disabled, focused: node === document.activeElement }
      })
      return {
        selected: api.selectedScrollSnap(), previous: api.previousScrollSnap(),
        canPrevious: api.canScrollPrev(), canNext: api.canScrollNext(),
        snaps: api.scrollSnapList(), progress: api.scrollProgress(), offset: offsetLocation.get(),
        visible: api.slidesInView().slice().sort((a,b) => a-b), loop: options.loop,
        viewport: box(api.rootNode()), controls,
        slideBoxes: api.slideNodes().map(box),
        events: [...window.carouselEvents],
      }
    })
    phases.push({ phase, state })
    if (screenshot) await page.screenshot({ path: path.join(artifacts, ["browser-carousel", style, mode, kind, phase].join("-") + ".png") })
  }
  await record("initial", true)
  if (kind === "one") {
    await page.evaluate(() => window.carouselApi.scrollNext())
    await record("boundary")
    return phases
  }
  if (kind === "rtl-loop") {
    await previous.click()
    await record("wrapped", true)
    await next.click()
    await record("wrap-back")
    return phases
  }
  await next.click()
  await record("next", true)
  await page.keyboard.press("ArrowRight")
  await record("arrow")
  await previous.click()
  await record("previous")
  if (kind === "horizontal") {
    await page.mouse.move(358, 150)
    await page.mouse.down()
    await page.mouse.move(126, 150, { steps: 10 })
    await page.waitForTimeout(210)
    await page.mouse.up()
    await record("drag", true)
  }
  if (kind === "grouped") {
    await page.evaluate(() => { document.querySelector('[data-testid="carousel"]').style.width = "264px" })
    await page.waitForFunction(() => window.carouselEvents.includes("resize"))
    await record("resize", true)
  }
  return phases
}

async function exerciseTouch(page, kind) {
  const session = await page.context().newCDPSession(page)
  const phases = []
  const vertical = kind === "vertical"
  const phasesToRun = kind === "editable" ? ["editable"] : ["main", "cross-first", "overlap"]
  for (const phase of phasesToRun) {
    await page.evaluate(() => window.carouselApi.scrollTo(0, true))
    const bounds = kind === "editable"
      ? await page.getByTestId("carousel-editor").boundingBox()
      : await page.evaluate(() => window.carouselApi.rootNode().getBoundingClientRect().toJSON())
    const { x, y, width, height } = bounds
    const start = vertical ? y : x
    const crossStart = vertical ? x : y
    const length = vertical ? height : width
    const crossLength = vertical ? width : height
    const crossFirst = phase === "cross-first"
    const overlap = phase === "overlap"
    const steps = overlap ? 24 : 12
    const secondContact = 14
    for (let i = 0; i <= steps; i++) {
      let main = start + length * 0.82
      let cross = crossStart + crossLength * 0.28
      if (crossFirst && i <= 3) {
        main -= length * 0.012 * i
        cross += crossLength * 0.12 * i
      } else {
        let progress = crossFirst ? (i - 3) / 9 : i / steps
        // Begin a short drag, then wait out its flick before the second finger joins.
        if (overlap) {
          progress = i < 3 ? 0.13 * i / 3
            : 0.13 + 0.87 * Math.max(0, i - secondContact) / (steps - secondContact)
        }
        main -= length * 0.67 * progress
        if (crossFirst) cross += crossLength * 0.36
      }
      const point = vertical ? { x: cross, y: main } : { x: main, y: cross }
      const points = [{ x: Math.round(point.x), y: Math.round(point.y), id: 0 }]
      if (overlap && i >= secondContact) points.push({ ...points[0], y: points[0].y + 16, id: 1 })
      await session.send("Input.dispatchTouchEvent", {
        type: i === 0 || (overlap && i === secondContact) ? "touchStart" : "touchMove",
        touchPoints: points,
      })
      await page.waitForTimeout(20)
    }
    await page.waitForTimeout(210)
    await session.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] })
    await page.waitForFunction(() => window.carouselApi.internalEngine().scrollBody.settled())
    const state = await page.evaluate(() => {
      const api = window.carouselApi
      return {
        advanced: api.canScrollPrev(),
        roles: [
          api.rootNode().closest('[data-slot="carousel"]').getAttribute("aria-roledescription"),
          api.slideNodes()[0].getAttribute("aria-roledescription"),
        ],
      }
    })
    if (state.advanced !== (phase === "main")) throw Error("Unexpected browser " + kind + " " + phase)
    if (state.roles.join(",") !== "carousel,slide") throw Error("Browser role descriptions changed")
    phases.push({ phase, state })
  }
  await session.detach()
  return phases
}
