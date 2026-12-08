import fs from "node:fs/promises"
import path from "node:path"
import "./generate.mjs"
import { createServer } from "vite"
import { chromium } from "playwright-core"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const entry = path.join(root, "chart-deps/node_modules/recharts/es6/index.js")
await fs.access(entry).catch(() => {
  throw Error("Run npm ci --prefix reference/chart-deps --legacy-peer-deps before capturing Chart")
})
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-chart"), resolve: {alias: {recharts: entry}},
  optimizeDeps: {entries: ["chart.html"]},
  server: {port: 4232, strictPort: true, hmr: {overlay:false}},
})
const kinds = ["bar", "stack", "line", "area", "pie", "radar", "radial"]
const keyboard = process.argv.includes("--keyboard")
const touch = process.argv.includes("--touch")
const profiles = process.argv.slice(2).filter(argument => argument !== "--keyboard" && argument !== "--touch")
const check = (ok, message) => { if (!ok) throw Error(message) }
let browser
try {
  await fs.mkdir(artifacts, {recursive: true})
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) for (const width of [360, 700]) {
    const key = [style,mode,width].join("-")
    if (profiles.length && !profiles.includes(key)) continue
    const page = await browser.newPage({viewport: {width,height: 460}, locale:"en-US", reducedMotion:"reduce", hasTouch:touch})
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const scenes = []
    for (const kind of kinds) {
      const params = new URLSearchParams({style,mode,kind})
      await page.goto("http://127.0.0.1:4232/chart.html?" + params)
      await page.waitForFunction(() => {
        const chart = document.querySelector('[data-testid=chart]')
        const svg = chart?.querySelector(".recharts-surface")
        return svg && Math.abs(chart.getBoundingClientRect().width - Number(svg.getAttribute("width"))) < 1
      })
      await page.evaluate(async () => {
        await document.fonts.ready
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
      })
      const read = () => page.evaluate(() => {
        const root = document.querySelector('[data-testid=chart]')
        const box = node => {
          if (!node) return null
          const {x,y,width,height} = node.getBoundingClientRect()
          return {x,y,width,height}
        }
        const svg = root.querySelector(".recharts-surface")
        const geometry = selector => [...svg.querySelectorAll(selector)].map(node => ({
          ...box(node), d: node.getAttribute("d"), fill: getComputedStyle(node).fill,
        }))
        const text = selector => [...root.querySelectorAll(selector)].map(node => ({
          ...box(node), label: node.textContent,
          tx: node.getAttribute("x"), ty: node.getAttribute("y"), fill: getComputedStyle(node).fill,
        }))
        const tip = root.querySelector(".chart-tooltip-content")
        const legend = root.querySelector(".recharts-legend-wrapper")
        return {
          root: box(root),
          x: text(".recharts-xAxis-tick-labels .recharts-cartesian-axis-tick-value"),
          y: text(".recharts-yAxis-tick-labels .recharts-cartesian-axis-tick-value"),
          polar: text(".recharts-polar-angle-axis-tick-value"),
          grid: geometry(".recharts-cartesian-grid-horizontal line, .recharts-polar-grid-concentric-polygon"),
          marks: geometry(".recharts-bar-rectangle path, .recharts-line-curve, .recharts-area-area, .recharts-pie-sector path, .recharts-radar-polygon, path.recharts-radial-bar-sector"),
          cursor: geometry(".recharts-tooltip-cursor"),
          radialBackground: geometry(".recharts-radial-bar-background-sector"),
          legend: box(legend),
          legendItems: text(".recharts-legend-wrapper > div > div"),
          tooltip: tip ? {
            ...box(tip), text: tip.innerText, rows: [...tip.querySelectorAll("span")].map(node=>node.textContent),
          } : null,
        }
      })
      const idle = await read()
      await page.screenshot({path: path.join(artifacts, "browser-chart-" + key + "-" + kind + "-idle.png")})
      const sampled = await page.evaluate(kind => {
        const root = document.querySelector('[data-testid=chart]')
        const box = root.getBoundingClientRect()
        if (kind === "pie" || kind === "radial") {
          const selector = kind === "pie" ? ".recharts-pie-sector path" : "path.recharts-radial-bar-sector"
          const shape = root.querySelector(selector)
          const {x,y,width,height} = shape.getBoundingClientRect()
          for (let i = 2; i < 15; i++) for (let j = 2; j < 15; j++) {
            const px = x+width*i/16, py=y+height*j/16
            if (document.elementFromPoint(px,py) === shape) return [px,py]
          }
          throw Error("No hit inside first sector")
        }
        if (kind === "radar") return [box.x+box.width/2, box.y+box.height*0.32]
        const tick = root.querySelectorAll(".recharts-xAxis-tick-labels .recharts-cartesian-axis-tick-value")[2]
        return [box.x+Number(tick.getAttribute("x")), box.y+box.height*0.43]
      }, kind)
      const pointer = sampled.map(Math.floor)
      await page.mouse.move(pointer[0], pointer[1])
      await page.locator(".chart-tooltip-content").waitFor({state:"visible", timeout:3000}).catch(async error => {
        console.error({kind, pointer, errors, chart: await page.locator('[data-testid=chart]').boundingBox(),
          tooltip: await page.locator(".recharts-tooltip-wrapper").count(), sampleTick: idle.x[2]})
        throw error
      })
      const hover = await read()
      check(hover.tooltip?.text.length, key+" "+kind+" has no tooltip content")
      await page.screenshot({path: path.join(artifacts, "browser-chart-" + key + "-" + kind + "-hover.png")})
      await page.mouse.move(4,4)
      const keys = keyboard ? await readKeyboard(page) : undefined
      const contact = touch ? await readTouch(page, pointer) : undefined
      scenes.push({kind,pointer,idle,hover,keyboard:keys,touch:contact})
    }
    check(!errors.length, errors.join("\n"))
    await fs.writeFile(path.join(artifacts, "browser-chart-" + key + ".json"), JSON.stringify(scenes,null,2))
    console.log(key + ": " + scenes.length + " chart families")
    await page.close()
  }
} finally {
  await browser?.close()
  await server.close()
}

async function readKeyboard(page) {
  const root = page.getByTestId("chart")
  const surface = root.locator(".recharts-surface")
  const states = []
  for (const [phase, key] of [
    ["focus", "Tab"], ["next", "ArrowRight"], ["escape", "Escape"],
    ["advance", "ArrowRight"], ["off", "Enter"], ["on", "Enter"],
  ]) {
    await page.keyboard.press(key)
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    const state = await root.evaluate(element => {
      const tip = element.querySelector(".chart-tooltip-content")
      return {
        text: tip && getComputedStyle(tip).visibility === "visible" ? tip.innerText : null,
        cursor: element.querySelector(".recharts-tooltip-cursor") !== null,
      }
    })
    states.push({phase, ...state})
  }
  check(await surface.getAttribute("tabindex") === "0", "Chart has no tab stop")
  return states
}

async function readTouch(page, [x, y]) {
  // Start without mouse-hover or keyboard state from the visual capture.
  await page.reload()
  const root = page.getByTestId("chart")
  const surface = root.locator(".recharts-surface")
  await surface.waitFor({state:"visible"})
  const session = await page.context().newCDPSession(page)
  const read = () => root.evaluate(element => {
    const tip = element.querySelector(".chart-tooltip-content")
    return tip && getComputedStyle(tip).visibility === "visible" ? tip.innerText : null
  })
  const initial = await read()
  check(initial === null, "Chart already shows a tooltip before touch")
  for (let i = 0; i <= 12; i++) {
    await session.send("Input.dispatchTouchEvent", {
      type: i === 0 ? "touchStart" : "touchMove",
      touchPoints: [{ x: x - (12 - i) * 3, y }],
    })
    await page.waitForTimeout(20)
  }
  const during = await read()
  await session.send("Input.dispatchTouchEvent", { type:"touchEnd", touchPoints:[] })
  await page.waitForTimeout(220)
  const after = await read()
  const accessibility = await session.send("Accessibility.getFullAXTree")
  const application = accessibility.nodes.some(node => node.role?.value === "application")
  await session.detach()
  check(during !== null && after === during && application, "Browser Chart touch and accessibility changed")
  return { during, after, application }
}
