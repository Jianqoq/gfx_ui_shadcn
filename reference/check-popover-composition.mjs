import assert from "node:assert/strict"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const entry = path.join(root, "calendar-deps/node_modules/react-day-picker/dist/esm/index.js")
const port = 4294
const server = await createServer({
  root,
  configLoader: "runner",
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-popover-composition"),
  resolve: { alias: { "react-day-picker": entry } },
  optimizeDeps: {
    entries: ["popover-composition.html"],
    include: ["react", "react-dom/client", "@base-ui/react/popover", "@base-ui/react/preview-card", "react-day-picker"],
  },
  server: { port, strictPort: true, watch: null },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: "chrome", headless: true })
  const page = await browser.newPage({ viewport: { width: 960, height: 800 }, reducedMotion: "reduce", timezoneId: "UTC" })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const query = new URLSearchParams({ style, mode })
    await page.goto(`http://127.0.0.1:${port}/popover-composition.html?${query}`)
    await page.waitForFunction(() => typeof window.setPopoverSlot === "function")
    for (const part of ["trigger", "content", "header", "title", "description"]) {
      assert.equal(await page.getByTestId(part).getAttribute("data-slot"), `popover-${part}`)
    }
    assert.equal(await page.locator('[data-slot="popover"]').count(), 0)
    const color = id => page.getByTestId(id).evaluate(node => getComputedStyle(node).backgroundColor)
    const standalone = await color("standalone")
    assert.notEqual(standalone, "rgba(0, 0, 0, 0)")
    for (const slot of [undefined, "popover-content", "custom", undefined]) {
      await page.evaluate(slot => window.setPopoverSlot(slot), slot)
      await page.waitForFunction(slot => document.querySelector('[data-testid="content"]').dataset.slot === slot,
        slot ?? "popover-content")
      assert.equal(await color("direct"), slot === "custom" ? standalone : "rgba(0, 0, 0, 0)")
      assert.equal(await color("nested"), standalone)
    }
    console.log(`${style}/${mode}: Popover slots and both Calendar background paths passed`)
  }
} finally {
  await browser?.close()
  await server.close()
}
