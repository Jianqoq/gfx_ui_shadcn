// Read retained DOM geometry and grapheme-level line breaks from the immutable Bubble source.
import assert from "node:assert/strict"
import fs from "node:fs/promises"
import { createHash } from "node:crypto"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const capture = process.argv.includes("--capture")
const artifacts = path.resolve(root, "../artifacts")
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-bubble-wrap"),
  optimizeDeps: { entries: [path.join(root, "bubble-wrap.html")] },
  server: { port: 4293, strictPort: true },
})

const states = [
  { id: "wide", width: 830 },
  { id: "narrow", width: 230 },
  { id: "tight", width: 125 },
  { id: "restored", width: 230 },
  { id: "min-content", width: 830, intrinsic: "min-content" },
  { id: "max-content", width: 830, intrinsic: "max-content" },
]

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 980, height: 1360 } })
  const profiles = []
  if (capture) await fs.mkdir(artifacts, { recursive: true })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto("http://127.0.0.1:4293/bubble-wrap.html?" + new URLSearchParams({ style, mode }))
    await page.getByTestId("grapheme-link").waitFor()
    await page.evaluate(() => document.fonts.ready)
    const profilesStates = []
    for (const state of states) {
      const parts = await page.evaluate(({ width, intrinsic }) => {
        const result = []
        for (const host of document.querySelectorAll("[data-probe-host]")) {
          const bubble = host.querySelector("[data-probe-bubble]")
          const content = bubble.querySelector("[data-testid]")
          host.style.width = width + "px"
          bubble.style.width = intrinsic ?? ""
          bubble.style.maxWidth = intrinsic ? "none" : ""
          content.style.width = intrinsic ?? ""
          content.style.maxWidth = intrinsic ? "none" : ""
          const text = content.firstChild
          const rows = []
          const segmenter = new Intl.Segmenter("en", { granularity: "grapheme" })
          const range = document.createRange()
          for (const { index, segment } of segmenter.segment(text.data)) {
            range.setStart(text, index)
            range.setEnd(text, index + segment.length)
            const area = range.getBoundingClientRect()
            const prev = rows.at(-1)
            if (prev?.y === area.y) {
              prev.text += segment
              prev.right = Math.max(prev.right, area.right)
            } else {
              rows.push({ y: area.y, left: area.left, right: area.right, text: segment })
            }
          }
          const box = content.getBoundingClientRect()
          result.push({
            id: content.dataset.testid, source: text.data, tag: content.localName,
            overflowWrap: getComputedStyle(content).overflowWrap, width: box.width, height: box.height,
            rows: rows.map(row => ({ text: row.text.trimEnd(), width: row.right - row.left })),
          })
        }
        return result
      }, state)
      assert.equal(parts.length, 12)
      assert.ok(parts.every(part => part.overflowWrap === "break-word"))
      for (let index = 0; index < parts.length; index += 3) {
        for (const part of parts.slice(index + 1, index + 3)) {
          const baseline = parts[index]
          assert.deepEqual(part.rows, baseline.rows, state.id + " " + part.id)
          assert.equal(part.width, baseline.width, state.id + " " + part.id)
          assert.equal(part.height, baseline.height, state.id + " " + part.id)
        }
      }
      if (capture && (state.id === "narrow" || state.id === "tight")) {
        await page.screenshot({
          path: path.join(artifacts, "browser-bubble-wrap-" + style + "-" + mode + "-" + state.id + ".png"),
        })
      }
      profilesStates.push({ ...state, parts })
    }
    const lookup = id => profilesStates.find(state => state.id === id).parts.find(part => part.id === "identifier-text")
    assert.equal(lookup("wide").rows.length, 1)
    assert.ok(lookup("tight").rows.length > lookup("narrow").rows.length)
    assert.deepEqual(lookup("narrow"), lookup("restored"))
    assert.equal(lookup("min-content").width, lookup("max-content").width)
    assert.equal(lookup("min-content").rows.length, 1)
    profiles.push({ style, mode, states: profilesStates })
    console.log(style, mode, profilesStates.reduce((n, state) => n + state.parts.length, 0), "Bubble wrap cases")
  }
  const sources = {}
  for (const relative of ["upstream/base/bubble.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css"]) {
    sources[relative] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", relative))).digest("hex")
  }
  const output = path.resolve(root, "../tests/fixtures/bubble-wrap-browser.json")
  const compactStates = profiles[0].states.map(state => ({
    ...state,
    parts: state.parts.filter(part => part.tag === "div"),
  }))
  for (const profile of profiles) assert.deepEqual(
    profile.states.map(state => ({ ...state, parts: state.parts.filter(part => part.tag === "div") })),
    compactStates,
    profile.style + " " + profile.mode
  )
  const themes = profiles.map(({ style, mode }) => ({ style, mode }))
  await fs.writeFile(output, JSON.stringify({ sources, profiles: themes, states: compactStates }, null, 2) + "\n")
} finally {
  await browser?.close()
  await server.close()
}
