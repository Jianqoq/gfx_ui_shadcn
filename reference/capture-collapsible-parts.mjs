import assert from "node:assert/strict"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const artifacts = path.join(root, "../artifacts")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-collapsible-parts"),
  optimizeDeps: { entries: ["collapsible-render.html"] },
  server: { port: 4278, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const page = await browser.newPage({ viewport: { width: 360, height: 220 } })
  const errors = []
  page.on("pageerror", error => errors.push(error.message))
  const reports = {}
  for (const scenario of ["parts-unmount", "parts-retained", "parts-found"]) {
    await page.goto("http://127.0.0.1:4278/collapsible-render.html?case=" + scenario)
    const toggle = page.getByRole("button", { name: "Toggle details" })
    const root = page.getByRole("region", { name: "Disclosure" })
    const original = await root.elementHandle()
    await page.getByRole("region", { name: "Panel" }).waitFor()
    const originalPanel = await page.getByTestId("panel").elementHandle()
    const read = async action => {
      assert(await original.evaluate(element => element.isConnected))
      return await page.evaluate(action => {
        const root = document.querySelector('[data-testid="root"]')
        const panel = document.querySelector('[data-testid="panel"]')
        const trigger = document.querySelector('[data-testid="toggle"]')
        const box = panel?.getBoundingClientRect()
        const visible = Boolean(box?.width && box?.height)
        if (panel && trigger.getAttribute("aria-expanded") === "true") {
          if (trigger.getAttribute("aria-controls") !== panel.id) {
            throw new Error("Control relationship misses authored id")
          }
        }
        if (root.localName !== "section" || root.dataset.slot !== "authored-root" ||
          (panel && (panel.localName !== "article" || panel.dataset.slot !== "authored-panel" ||
            panel.parentNode !== root))) {
          throw new Error("Missing authored surface")
        }
        return {
          action, expanded: trigger.getAttribute("aria-expanded") === "true",
          x: visible ? box.x : null, y: visible ? box.y : null,
          width: visible ? box.width : null, height: visible ? box.height : null,
          mounts: window.disclosurePartState.mounts,
        }
      }, action)
    }
    const states = [await read("open")]
    if (scenario === "parts-unmount") {
      await page.screenshot({ path: path.join(artifacts, "browser-collapsible-parts.png") })
    }
    await toggle.click()
    await page.waitForFunction(() => document.querySelector('[data-testid="toggle"]').getAttribute("aria-expanded") === "false")
    if (scenario === "parts-unmount") await page.getByTestId("panel").waitFor({ state: "detached" })
    assert.equal(await originalPanel.evaluate(node => node.isConnected), scenario !== "parts-unmount")
    states.push(await read("close"))
    if (scenario === "parts-found") {
      await page.getByTestId("panel").dispatchEvent("beforematch")
    } else {
      await toggle.click()
    }
    await page.getByRole("region", { name: "Panel" }).waitFor()
    assert.equal(await originalPanel.evaluate(node => node === document.querySelector('[data-testid="panel"]')),
      scenario !== "parts-unmount")
    states.push(await read("reopen"))
    reports[scenario] = states
  }
  assert.deepEqual(errors, [])
  await fs.mkdir(artifacts, { recursive: true })
  await fs.writeFile(path.join(artifacts, "browser-collapsible-parts.json"), JSON.stringify(reports, null, 2) + "\n")
  console.log("9 official authored Root and Panel states captured")
} finally {
  await browser?.close()
  await server.close()
}
