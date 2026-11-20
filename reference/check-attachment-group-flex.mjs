import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "attachment.html"
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-group-flex"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4258, strictPort: true },
})

async function selection(page, style, mode) {
  await page.goto("http://127.0.0.1:4258/" + entry + "?style=" + style + "&mode=" + mode)
  await page.addStyleTag({ content: `@layer base {
     .recipe-flex-authored { flex: 3 2 37px; }
     .recipe-flex-authored.recipe-flex-next { flex: 2 2 54px; }
     .recipe-flex-wrapper { flex: 1 1 37px; }
   }` })
  const result = await page.getByTestId("group").evaluate(group => {
    const element = (tag, width, className) => {
      const child = document.createElement(tag)
      child.style.width = width + "px"
      child.style.height = "40px"
      child.className = className
      return child
    }
    const direct = element("section", 96, "recipe-flex-authored")
    const wrapper = element("div", 20, "recipe-flex-wrapper")
    const nested = element("article", 40, "recipe-flex-authored")
    const staticSlot = element("section", 56, "")
    const marked = [direct, nested, staticSlot]
    for (const child of marked) child.dataset.slot = "attachment"
    wrapper.append(nested)
    group.replaceChildren(direct, wrapper, staticSlot)
    group.style.width = "150px"

    const read = child => {
      const css = getComputedStyle(child)
      return [Number(css.flexGrow), Number(css.flexShrink), css.flexBasis,
        child.getBoundingClientRect().width, css.scrollSnapAlign]
    }
    const snapshot = () => [direct, wrapper, nested, staticSlot].map(read)
    const original = snapshot()
    direct.classList.add("recipe-flex-next")
    const covered = snapshot()
    direct.removeAttribute("data-slot")
    const released = snapshot()
    direct.dataset.slot = "attachment"
    const restored = snapshot()
    return [original, covered, released, restored]
  })
  const [original, covered, released, restored] = result
  const active = [0, 0, "auto", 96, "start"]
  assert.deepEqual(original[0], active)
  assert.deepEqual(covered[0], active)
  assert.deepEqual(restored[0], active)
  assert.deepEqual(original[1].slice(0, 3), [1, 1, "37px"])
  assert.deepEqual(original[2].slice(0, 3), [3, 2, "37px"])
  assert.deepEqual(original[3], [0, 0, "auto", 56, "start"])
  assert.deepEqual(released[0].slice(0, 3), [2, 2, "54px"])
  assert.ok(released[0][3] < 96)
  assert.equal(released[0][4], "none")
  console.log(style, mode, "direct selectors, live release, authored width and nested isolation verified")
}

await server.listen()
let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ reducedMotion: "reduce" })
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) await selection(page, style, mode)
  }
} finally {
  await browser?.close()
  await server.close()
}
