import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = "card-font-fallback.html"
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-card-inline-whitespace"),
  optimizeDeps: { entries: [path.join(root, entry)] },
  server: { port: 4384, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage()
  const errors = []
  page.on("pageerror", error => errors.push(error.message))
  let parts = 0
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) {
      await page.goto("http://127.0.0.1:4384/" + entry + "?case=latin&style=" + style + "&mode=" + mode)
      await page.getByTestId("card").waitFor()
      await page.evaluate(() => document.fonts.ready)
      for (const part of ["title", "description"]) {
        const measurements = await page.getByTestId(part).evaluate(node => {
          function element(tag, ...children) {
            const child = document.createElement(tag)
            if (tag === "a") child.href = "#docs"
            child.append(...children)
            return child
          }
          function measure(children) {
            node.replaceChildren(...children)
            const range = document.createRange()
            range.selectNodeContents(node)
            return {
              text: node.innerText,
              width: range.getBoundingClientRect().width,
              linkWidth: node.querySelector("a")?.getBoundingClientRect().width ?? null,
            }
          }
          const after = text => measure(["A\u200b", element("a", element("span", text)), " C"])
          return {
            after: after("\n\tB"),
            control: after("B"),
            ordinary: after(" \tB"),
            carriageReturn: after("\rB"),
            before: measure(["A\t", element("span", "\n \u200b B")]),
            beforeControl: measure(["A", element("span", "\u200b B")]),
            retainedTail: measure(["A\u200b ", "\n", "B"]),
            removedTail: measure(["A\u200b", "\n", " ", "B"]),
            retainedBefore: measure(["A ", "\n", "\u200bB"]),
            removedBefore: measure(["A\n", " ", "\u200bB"]),
            nextTextRun: measure(["A\u200b\n", element("a", " B")]),
            nextSpaceScope: measure(["A\u200b\n", element("span", " "), "B"]),
            hard: measure(["A\u200b", element("br"), element("a", "B"), " C"]),
          }
        })
        const label = [style, mode, part].join("/")
        assert.deepEqual(measurements.after, measurements.control, label)
        assert.equal(measurements.after.text, "A\u200bB C", label)
        assert.equal(measurements.ordinary.text, "A\u200b B C", label)
        assert.ok(measurements.ordinary.linkWidth > measurements.control.linkWidth, label)
        assert.equal(measurements.carriageReturn.text, "A\u200b B C", label)
        assert.deepEqual(measurements.before, measurements.beforeControl, label)
        assert.equal(measurements.before.text, "A\u200b B", label)
        assert.equal(measurements.retainedTail.text, "A\u200b B", label)
        assert.equal(measurements.removedTail.text, "A\u200bB", label)
        assert.equal(measurements.retainedBefore.text, "A \u200bB", label)
        assert.equal(measurements.removedBefore.text, "A\u200bB", label)
        assert.equal(measurements.nextTextRun.text, "A\u200b B", label)
        assert.ok(measurements.nextTextRun.linkWidth > measurements.control.linkWidth, label)
        assert.equal(measurements.nextSpaceScope.text, "A\u200b B", label)
        assert.equal(measurements.hard.text, "A\u200b\nB C", label)
        parts++
      }
    }
  }
  assert.deepEqual(errors, [])
  console.log("Card inline whitespace:", parts, "source parts in Chromium", browser.version())
} finally {
  await browser?.close()
  await server.close()
}
