import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const project = path.join(root, "..")
const artifacts = path.join(project, "artifacts")
const styles = ["nova", "vega"]
// Reproduce the official RTL transform for the classes used by these two recipes.
// https://github.com/shadcn-ui/ui/blob/main/packages/shadcn/src/utils/transformers/transform-rtl.ts
const spacing = source => source.replace(/\bp([lr])-(?=\d)/g, (_, side) => side === "l" ? "ps-" : "pe-")
for (const style of styles) {
  const directory = path.join(root, "generated", style)
  const pagination = await fs.readFile(path.join(directory, "pagination.tsx"), "utf8")
  const button = await fs.readFile(path.join(directory, "button.tsx"), "utf8")
  assert.equal(pagination.split("cn-rtl-flip").length, 3)
  assert.match(pagination, /pl-[\d.]+!/)
  assert.match(pagination, /pr-[\d.]+!/)
  await fs.writeFile(path.join(directory, "button-logical.tsx"), spacing(button))
  await fs.writeFile(path.join(directory, "pagination-logical.tsx"), spacing(pagination)
    .replaceAll("cn-rtl-flip", "rtl:rotate-180").replace('from "./button"', 'from "./button-logical"'))
}

const port = 4360
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-pagination-directions"),
  optimizeDeps: { entries: ["pagination-directions.html"] },
  server: { port, strictPort: true, watch: null },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true })
  await fs.mkdir(artifacts, { recursive: true })
  const profiles = []
  for (const style of styles) for (const palette of ["light", "dark"]) {
    for (const recipe of ["physical", "logical"]) for (const width of [580, 720]) {
      const page = await browser.newPage({ viewport: { width, height: 140 } })
      try {
        const query = new URLSearchParams({ style, palette, recipe })
        await page.goto("http://127.0.0.1:" + port + "/pagination-directions.html?" + query)
        await page.locator('[data-phase="initial"]').waitFor()
        await page.evaluate(() => document.fonts.ready)
        const nav = page.getByTestId("pagination")
        const original = await nav.elementHandle()
        const states = []
        for (const phase of ["initial", "context", "inherited", "reset", "restored"]) {
          if (phase !== "initial") {
            await page.evaluate(value => window.setPaginationDirectionPhase(value), phase)
            await page.locator('[data-phase="' + phase + '"]').waitFor()
          }
          await nav.evaluate(async element => {
            element.getBoundingClientRect()
            await Promise.allSettled(element.getAnimations({ subtree: true }).map(animation => animation.finished))
          })
          const state = await nav.evaluate((nav, phase) => {
            const origin = nav.getBoundingClientRect()
            const bounds = node => {
              const box = node.getBoundingClientRect()
              return [box.x - origin.x, box.y - origin.y, box.width, box.height]
            }
            const list = nav.querySelector("ul")
            const parts = Object.fromEntries(Array.from(nav.querySelectorAll("[data-testid]"), node => {
              const svg = node.querySelector("svg")
              const label = node.querySelector("span")
              const style = getComputedStyle(node)
              return [node.dataset.testid, {
                box: bounds(node),
                icon: svg ? bounds(svg) : null,
                rotation: svg ? getComputedStyle(svg).rotate : null,
                padding: [Number.parseFloat(style.paddingLeft), Number.parseFloat(style.paddingRight)],
                label: label && getComputedStyle(label).display !== "none" ? bounds(label) : null,
              }]
            }))
            return { phase, direction: getComputedStyle(list).direction, list: bounds(list), parts }
          }, phase)
          const rtl = phase === "inherited"
          const rotates = recipe === "logical" && (rtl || phase === "reset")
          assert.equal(state.direction, rtl ? "rtl" : "ltr")
          assert.equal(state.parts.previous.box[0] > state.parts.next.box[0], rtl)
          assert.equal(state.parts.previous.rotation, rotates ? "180deg" : "none")
          assert.equal(state.parts.next.rotation, rotates ? "180deg" : "none")
          assert.equal(state.parts.ellipsis.rotation, "none")
          assert.equal(Boolean(state.parts.previous.label), width >= 640)
          assert.equal(Boolean(state.parts.next.label), width >= 640)
          assert.equal(state.parts.previous.padding[recipe === "logical" && rtl ? 1 : 0], style === "nova" ? 6 : 8)
          assert.equal(state.parts.next.padding[recipe === "logical" && rtl ? 0 : 1], style === "nova" ? 6 : 8)
          states.push(state)
          if (phase === "inherited" && process.argv.includes("--capture")) {
            await page.screenshot({ path: path.join(artifacts,
              "browser-pagination-directions-" + [style, palette, recipe, width].join("-") + ".png") })
          }
        }
        assert.ok(await original.evaluate(element => element === document.querySelector("nav")))
        assert.equal(await nav.getByRole("button").count(), 3)
        const previous = nav.getByRole("button", { name: "Go to previous page" })
        assert.equal(await previous.evaluate(element => element.tagName), "A")
        assert.equal(await previous.getAttribute("href"), "#previous")
        assert.equal(await page.getByTestId("current").getAttribute("aria-current"), "page")
        const colorStates = []
        if (recipe === "physical" && width === 720) {
          const ellipsis = page.getByTestId("ellipsis")
          for (const [phase, parent, local] of [
            ["fallback", "", ""],
            ["ancestor", "#d7205b", ""],
            ["local", "#d7205b", "#1779ea"],
            ["ancestor-changed", "#ab481d", "#1779ea"],
            ["revealed", "#ab481d", ""],
            ["restored", "", ""],
          ]) {
            const state = await ellipsis.evaluate((element, { phase, parent, local }) => {
              element.parentElement.style.color = parent
              element.style.color = local
              const svg = element.querySelector("svg")
              const bounds = svg.getBoundingClientRect()
              const context = document.createElement("canvas").getContext("2d")
              context.fillStyle = getComputedStyle(svg).color
              context.fillRect(0, 0, 1, 1)
              const rgb = Array.from(context.getImageData(0, 0, 1, 1).data).slice(0, 3)
              return { phase, box: [bounds.x, bounds.y, bounds.width, bounds.height], rgb }
            }, { phase, parent, local })
            assert.deepEqual(state.box, colorStates[0]?.box ?? state.box)
            colorStates.push(state)
            if (process.argv.includes("--capture")) {
              await page.screenshot({ path: path.join(artifacts,
                `browser-pagination-ellipsis-${style}-${palette}-${phase}.png`) })
            }
          }
          assert.deepEqual(colorStates.map(({ rgb }) => rgb), [
            colorStates[0].rgb, [215, 32, 91], [23, 121, 234],
            [23, 121, 234], [171, 72, 29], colorStates[0].rgb,
          ])
        }
        profiles.push({ style, palette, recipe, width, colorStates, states })
        console.log(style, palette, recipe, width, "directions passed")
      } finally {
        await page.close()
      }
    }
  }

  const files = [
    "reference/check-pagination-directions.mjs", "reference/pagination-directions.html",
    "reference/pagination-directions.tsx", "upstream/base/pagination.tsx", "upstream/base/button.tsx",
    "upstream/styles/nova.css", "upstream/styles/vega.css",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(project, file))).digest("hex"),
  ])))
  const fixture = path.join(project, "tests/fixtures/pagination-directions-browser.json")
  if (process.argv.includes("--write")) {
    const rows = profiles.map(({ states, ...profile }) =>
      "    " + JSON.stringify(profile).slice(0, -1) + ', "states": [\n'
      + states.map(state => "      " + JSON.stringify(state)).join(",\n")
      + "\n    ]}")
    await fs.writeFile(fixture, '{\n  "profiles": [\n' + rows.join(",\n")
      + '\n  ],\n  "sources": ' + JSON.stringify(sources) + "\n}\n")
  } else {
    assert.deepEqual({ profiles, sources }, JSON.parse(await fs.readFile(fixture, "utf8")))
  }
} finally {
  await browser?.close()
  await server.close()
}
