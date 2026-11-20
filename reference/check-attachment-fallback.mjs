import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "attachment.html"
const output = path.resolve(root, "../artifacts/attachment-fallback")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-attachment-fallback"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4256, strictPort: true },
})

function findNode(root, predicate) {
  if (predicate(root)) return root
  for (const child of [...(root.children ?? []), ...(root.shadowRoots ?? [])]) {
    const found = findNode(child, predicate)
    if (found) return found
  }
}

function isId(needle) {
  return node => {
    const attributes = node.attributes ?? []
    for (let i = 0; i < attributes.length; i += 2) {
      if (attributes[i] === "id" && attributes[i + 1] === needle) return true
    }
    return false
  }
}

async function state(image, page, { direction, alt }) {
  await image.evaluate(async (node, { direction, alt }) => {
    node.id = "failed-attachment"
    node.dir = direction
    if (alt === null) node.removeAttribute("alt")
    else node.alt = alt
    node.src = "data:image/png,attachment-fallback-invalid"
    await node.decode().then(
      () => { throw new Error("Malformed image decoded successfully") },
      error => { if (error.name !== "EncodingError") throw error },
    )
  }, { direction, alt })

  const session = await page.context().newCDPSession(page)
  try {
    const tree = await session.send("DOM.getDocument", { depth: -1, pierce: true })
    const host = findNode(tree.root, isId("failed-attachment"))
    assert.ok(host, "Missing native HTML image")
    const fallbacks = {}
    for (const name of ["alttext-container", "alttext-image", "alttext"]) {
      const fallback = findNode(host, isId(name))
      assert.ok(fallback, "Missing user-agent " + name)
      const { object } = await session.send("DOM.resolveNode", { backendNodeId: fallback.backendNodeId })
      const { result } = await session.send("Runtime.callFunctionOn", {
        objectId: object.objectId,
        functionDeclaration: `function () {
          const base = document.getElementById("failed-attachment").getBoundingClientRect()
          const rectangles = Array.from(this.getClientRects(), r => [r.x-base.x, r.y-base.y, r.width, r.height])
          return { rectangles, border: parseFloat(getComputedStyle(this).borderTopWidth) }
        }`,
        returnByValue: true,
      })
      fallbacks[name] = result.value
    }
    return fallbacks
  } finally {
    await session.detach()
  }
}

async function run(page, style, mode) {
  await page.goto("http://127.0.0.1:4256/" + entry + "?style=" + style + "&mode=" + mode)
  const image = page.getByTestId("image-media").locator("img")
  await image.evaluate(node => node.decode())
  const width = await image.evaluate(node => node.getBoundingClientRect().width)
  const prefix = style + "-" + mode
  for (const direction of ["ltr", "rtl"]) {
    const fallback = await state(image, page, { direction, alt: "Blue attachment" })
    const markerX = direction === "rtl" ? width - 16 : 0
    assert.deepEqual(fallback["alttext-image"].rectangles, [[markerX, 0, 16, 16]])
    const text = fallback.alttext.rectangles
    assert.equal(text.length, 2)
    assert.equal(text[1][1] - text[0][1], 20)
    if (direction === "rtl") {
      assert.equal(text[0][0] + text[0][2], width - 16)
      assert.equal(text[1][0] + text[1][2], width)
    } else {
      assert.equal(text[0][0], 16)
      assert.equal(text[1][0], 0)
    }
    await image.screenshot({ path: path.join(output, prefix + "-" + direction + ".png") })
  }
  for (const alt of ["", null]) {
    const fallback = await state(image, page, { direction: "ltr", alt })
    assert.deepEqual(fallback["alttext-container"], { rectangles: [[0, 0, width, 20]], border: 1 })
    assert.deepEqual(fallback["alttext-image"].rectangles, [[2, 2, 16, 16]])
    await image.screenshot({ path: path.join(output, prefix + (alt === null ? "-absent" : "-empty") + ".png") })
  }
  console.log(prefix, "both inline directions and both textless fallback states verified")
}

await fs.mkdir(output, { recursive: true })
await server.listen()
let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ reducedMotion: "reduce" })
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) await run(page, style, mode)
  }
} finally {
  await browser?.close()
  await server.close()
}
