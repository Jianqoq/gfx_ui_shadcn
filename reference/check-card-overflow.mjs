import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "card-alignment.html"
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-card-overflow"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4237, strictPort: true },
})
await server.listen()

let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage()
  for (const [style, spacing] of [["nova", 16], ["vega", 24]]) {
    await page.goto("http://127.0.0.1:4237/" + entry + "?style=" + style)
    const source = page.getByTestId("card")
    await source.waitFor()
    const sizes = await source.evaluate(card => {
      const size = node => {
        const { width, height } = node.getBoundingClientRect()
        return [width, height]
      }
      return [["flex", "row"], ["flex", "column"], ["grid", "row"]].map(([display, flexDirection]) => {
        const parent = document.createElement("div")
        Object.assign(parent.style, { display, flexDirection, width: "96px", height: "80px" })
        const clone = card.cloneNode(false)
        clone.removeAttribute("data-testid")
        const child = document.createElement("div")
        Object.assign(child.style, { width: "200px", height: "144px", flexShrink: "0" })
        clone.append(child)
        parent.append(clone)
        card.parentElement.append(parent)
        const hidden = size(clone)
        const contents = size(child)
        assertOverflow(getComputedStyle(clone).overflow, "hidden")
        clone.style.overflow = "visible"
        const visible = size(clone)
        parent.remove()
        return { display, flexDirection, hidden, visible, contents }
      })
      function assertOverflow(value, expected) {
        if (value !== expected) throw new Error("Expected " + expected + " overflow, got " + value)
      }
    })
    const unboundedHeight = 144 + 2 * spacing
    assert.deepEqual(sizes.map(result => result.hidden), [[96, 80], [96, 80], [96, 80]])
    assert.deepEqual(sizes.map(result => result.contents), [[200, 144], [200, 144], [200, 144]])
    assert.deepEqual(sizes.map(result => result.visible), [[200, 80], [96, unboundedHeight], [200, unboundedHeight]])
    for (const mode of ["light", "dark"]) {
      await page.goto("http://127.0.0.1:4237/" + entry + "?" + new URLSearchParams({ style, mode }))
      await source.waitFor()
      const positioned = await source.evaluate(card => {
        const outer = document.createElement("div")
        outer.dir = "ltr"
        Object.assign(outer.style, { position: "relative", width: "240px", height: "160px" })
        const clone = card.cloneNode(false)
        Object.assign(clone.style, { width: "80px", height: "72px", marginLeft: "24px" })
        const target = document.createElement("button")
        Object.assign(target.style, {
          position: "absolute", left: "114px", top: "30px", width: "16px", height: "12px",
          background: "#d9377d",
        })
        const header = card.querySelector('[data-slot="card-header"]').cloneNode(false)
        outer.append(clone)
        card.parentElement.replaceChildren(outer)
        const origin = outer.getBoundingClientRect()
        const rows = []
        for (const nested of [false, true]) {
          clone.replaceChildren(...(nested ? [header] : [target]))
          if (nested) header.replaceChildren(target)
          for (const position of ["static", "relative"]) {
            clone.style.position = position
            const bounds = target.getBoundingClientRect()
            rows.push({
              nested,
              position,
              anchor: target.offsetParent === outer ? "outer" : target.offsetParent === clone ? "card" : "header",
              x: bounds.x - origin.x,
              y: bounds.y - origin.y,
              hit: document.elementFromPoint(bounds.x + 4, bounds.y + 4) === target,
            })
          }
        }
        return rows
      })
      assert.deepEqual(positioned, [false, true].flatMap(nested => [
        { nested, position: "static", anchor: "outer", x: 114, y: 30, hit: true },
        { nested, position: "relative", anchor: "card", x: 138, y: 30, hit: false },
      ]))
      console.log(style, mode, JSON.stringify(positioned))
    }
    console.log(style, JSON.stringify(sizes))
  }
} finally {
  await browser?.close()
  await server.close()
}
