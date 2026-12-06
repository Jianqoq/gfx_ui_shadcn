import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const origin = "http://127.0.0.1:4277"
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-collapsible-render"),
  optimizeDeps: { entries: ["collapsible-render.html"] },
  server: { port: 4277, strictPort: true },
})
const cases = ["button", "div", "link", "link-component-cancel", "link-default-cancel", "submit",
  "veto", "disabled-button", "disabled-div", "fieldset-button", "fieldset-div"]

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 360, height: 220 } })
  const cdp = await page.context().newCDPSession(page)
  await cdp.send("Accessibility.enable")
  const errors = []
  page.on("pageerror", error => errors.push(error.message))
  const reports = {}
  for (const scenario of cases) {
    await page.goto(origin + "/collapsible-render.html?case=" + scenario)
    const trigger = page.getByTestId("trigger")
    const owner = await trigger.elementHandle()
    const read = async action => {
      assert.equal(await owner.evaluate(node => node.isConnected && node.dataset.testid === "trigger"), true)
      const { root: document } = await cdp.send("DOM.getDocument")
      const { nodeId } = await cdp.send("DOM.querySelector", { nodeId: document.nodeId, selector: '[data-testid="trigger"]' })
      const { nodes: [node] } = await cdp.send("Accessibility.getPartialAXTree", { nodeId, fetchRelatives: false })
      const properties = Object.fromEntries(node.properties.map(({ name, value }) => [name, value.value]))
      const state = await trigger.evaluate(el => ({
        tag: el.localName,
        slot: el.dataset.slot,
        width: el.getBoundingClientRect().width,
        height: el.getBoundingClientRect().height,
        focused: document.activeElement === el,
        controls: el.hasAttribute("aria-controls"),
        events: [...window.disclosureRenderEvents],
        navigated: location.hash === "#destination",
      }))
      assert.equal(state.slot, "authored-trigger")
      assert.equal(node.name.value, "Authored disclosure")
      assert.equal(node.role.value, "button")
      return { action, ...state, expanded: properties.expanded, disabled: properties.disabled ?? false }
    }
    const states = [await read("initial")]
    await page.keyboard.press("Tab")
    await page.keyboard.press("Enter")
    states.push(await read("enter"))
    if (scenario.startsWith("link")) await trigger.focus()
    await page.keyboard.press("Space")
    states.push(await read("space"))
    const child = await page.getByTestId("caption").boundingBox()
    await page.mouse.click(child.x + child.width / 2, child.y + child.height / 2)
    states.push(await read("child-click"))
    reports[scenario] = states
  }
  assert.deepEqual(errors, [])
  await fs.mkdir(artifacts, { recursive: true })
  await fs.writeFile(path.join(artifacts, "browser-collapsible-render.json"), JSON.stringify(reports, null, 2) + "\n")
  console.log(`${Object.keys(reports).length} official authored trigger cases captured`)
} finally {
  await browser?.close()
  await server.close()
}
