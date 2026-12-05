import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/browser-button-form-vite"),
  optimizeDeps: {
    entries: ["button-form.html"],
    include: ["react", "react-dom", "react-dom/client", "@base-ui/react/button", "@base-ui/react/input"],
  },
  server: { host: "127.0.0.1", port: 4348, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe" })
  const page = await browser.newPage({ viewport: { width: 480, height: 480 } })
  const errors = []
  page.on("pageerror", error => errors.push(error.message))
  await page.goto("http://127.0.0.1:4348/button-form.html")
  const control = name => page.getByTestId(name)
  const editor = control("before")
  const state = async () => ({ ...JSON.parse(await control("state").textContent()), before: await editor.inputValue() })
  const phases = {}
  await control("ordinary").click()
  await control("custom").click()
  phases.ordinary = await state()
  await editor.press("Enter")
  phases.blocked = await state()
  await control("remove-blocker").evaluate(e => e.click())
  await editor.press("Enter")
  phases.canceled = await state()
  await control("remove-cancel").evaluate(e => e.click())
  await editor.press("Enter")
  phases.implicit = await state()
  await control("submit").click()
  phases.explicit = await state()
  await editor.fill("")
  await control("submit").click()
  phases.invalid = { ...await state(), focused: await editor.evaluate(e => document.activeElement === e) }
  await control("external").click()
  phases.external = await state()
  await control("reset").click()
  phases.reset = await state()
  await control("hide-submit").evaluate(e => e.click())
  assert.equal(await control("submit").isVisible(), false)
  await editor.press("Enter")
  phases.hidden = await state()
  assert.deepEqual(errors, [])
  const submit = { submitter: "submit", data: [["before", "alpha"], ["action", "open"], ["after", "omega"]] }
  assert.deepEqual(phases.ordinary, { history: [], cancels: 0, before: "alpha" })
  assert.deepEqual(phases.blocked, phases.ordinary)
  assert.deepEqual(phases.canceled, { ...phases.ordinary, cancels: 1 })
  assert.deepEqual(phases.implicit.history, [submit])
  assert.deepEqual(phases.explicit.history, [submit, submit])
  assert.deepEqual(phases.invalid, { ...phases.explicit, before: "", focused: true })
  assert.deepEqual(phases.external.history.at(-1), { submitter: "external", data: [["before", ""], ["after", "omega"], ["action", "outside"]] })
  assert.deepEqual(phases.reset, { ...phases.external, before: "alpha" })
  assert.deepEqual(phases.hidden, { ...phases.reset, history: [...phases.reset.history, submit] })

  const files = ["upstream/base/button.tsx", "upstream/base/input.tsx", "reference/button-form.html",
    "reference/button-form.tsx", "reference/capture-button-form.mjs",
    "reference/node_modules/@base-ui/react/internals/use-button/useButton.mjs"]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(root, "..", file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(root, "../tests/fixtures/button-form-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, phases }, null, 2) + "\n")
  console.log("Official Button form actions captured")
} finally {
  await browser?.close()
  await server.close()
}
