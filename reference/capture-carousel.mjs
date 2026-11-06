import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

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
    for (const kind of ["horizontal", "grouped", "vertical", "rtl-loop", "one"]) {
      const page = await browser.newPage({ viewport: { width: 560, height: 470 } })
      const failures = []
      page.on("pageerror", error => failures.push(error.message))
      try {
        const q = new URLSearchParams({ style, mode, case: kind })
        await page.goto("http://127.0.0.1:" + port + "/carousel.html?" + q)
        await page.evaluate(() => document.fonts.ready)
        await page.waitForFunction(() => window.carouselApi)
        const phases = await exercise(page, style, mode, kind)
        if (failures.length) throw Error(failures.join("\n"))
        scenes.push({ style, mode, kind, phases })
      } finally {
        await page.close()
      }
    }
  }
  await fs.writeFile(path.join(artifacts, "browser-carousel.json"),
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
