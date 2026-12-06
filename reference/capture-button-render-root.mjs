import assert from "node:assert/strict"
import { execFile } from "node:child_process"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import path from "node:path"
import { promisify } from "node:util"
import "./generate.mjs"

const root = import.meta.dirname
const executable = process.argv[2] && path.resolve(process.argv[2])
const uia = []
const captureUiAutomation = promisify(execFile)
const port = 4350
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/browser-button-render-root-vite"),
  optimizeDeps: {
    entries: ["button-render-root.html"],
    include: ["react", "react-dom", "react-dom/client", "@base-ui/react/button"],
  },
  server: { host: "127.0.0.1", port, strictPort: true },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const scenarios = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 480, height: 360 } })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    const url = new URL(`http://127.0.0.1:${port}/button-render-root.html`)
    url.search = new URLSearchParams({ style, mode })
    await page.goto(url.href)
    await page.getByTestId("native").waitFor()
    await page.addStyleTag({ content: "* { transition-duration: 0s !important; }" })
    await page.evaluate(() => document.fonts.ready)
    const control = name => page.getByTestId(name)
    const command = name => control(name).evaluate(node => node.click())
    const history = async () => JSON.parse(await control("events").textContent())
    const read = name => control(name).evaluate(node => {
      const css = getComputedStyle(node)
      const { width, height } = node.getBoundingClientRect()
      return {
        tag: node.tagName, type: node.getAttribute("type"), slot: node.getAttribute("data-slot"),
        role: node.getAttribute("role"), ariaDisabled: node.getAttribute("aria-disabled"),
        renderDisabled: node.getAttribute("data-render-disabled"),
        tabIndex: node.tabIndex,
        authoredClass: node.classList.contains("authored-native-class"),
        buttonClass: node.classList.contains("button-consumer-class"),
        padding: [parseFloat(css.paddingLeft), parseFloat(css.paddingRight)],
        width, height,
      }
    })
    const initial = {}
    for (const name of ["native", "link", "custom"]) initial[name] = await read(name)
    const names = { native: "Archive", link: "Destination", custom: "Custom action" }
    for (const [id, name] of Object.entries(names)) {
      assert.equal(await page.getByRole("button", { name, exact: true }).getAttribute("data-testid"), id)
      initial[id].accessibleName = name
    }
    if (executable) {
      const { stdout } = await captureUiAutomation("pwsh.exe", [
        "-NoProfile", "-NonInteractive", "-File",
        path.join(root, "../tools/capture_button_uia_names.ps1"), "-Executable", executable,
      ], { timeout: 20000, windowsHide: true, env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode } })
      const nodes = JSON.parse(stdout)
      for (const [id, name] of Object.entries(names)) {
        assert.deepEqual(nodes[id], { name, role: "ControlType.Button" }, style + "/" + mode + "/" + id)
      }
      uia.push({ style, mode, nodes })
    }
    await command("check-refs")
    initial.events = await history()
    const native = {}
    for (const policy of ["allow", "prevent-default", "prevent-base"]) {
      await command("reset")
      await command(policy)
      await control("native").click()
      native[policy] = await history()
    }
    await command("reset")
    await command("allow")
    await control("native").press("Enter")
    native.enter = await history()
    const identity = await control("native").elementHandle()
    await command("toggle-size")
    const updated = await read("native")
    updated.retained = await control("native").evaluate((element, original) => element === original, identity)
    await identity.dispose()
    const invoke = async (name, gesture) => {
      await command("reset")
      await page.evaluate(() => window.history.replaceState(null, "", location.pathname + location.search))
      if (gesture === "click") {
        await control(name).click({ force: true })
      } else {
        await control(name).press(gesture)
      }
      return { events: await history(), hash: new URL(page.url()).hash }
    }
    const activation = { link: {}, custom: {} }
    for (const name of ["link", "custom"]) {
      for (const gesture of ["Space", "Enter", "click"]) {
        activation[name][gesture] = await invoke(name, gesture)
      }
    }
    await command("cancel-link-space")
    activation.link.blockedSpace = await invoke("link", "Space")
    await command("toggle-disabled")
    const disabled = {
      link: await read("link"), custom: await read("custom"),
      linkEnter: await invoke("link", "Enter"),
      linkClick: await invoke("link", "click"),
    }
    assert.deepEqual(errors, [])
    assert.deepEqual(initial.events, ["refs:true"])
    assert.equal(initial.native.tag, "BUTTON")
    assert.equal(initial.native.type, "submit")
    assert.equal(initial.native.slot, "authored-slot")
    assert.equal(initial.native.authoredClass && initial.native.buttonClass, true)
    assert.deepEqual(initial.native.padding, [24, 20])
    assert.equal(updated.retained, true)
    assert.ok(updated.height > initial.native.height)
    assert.deepEqual(updated.padding, initial.native.padding)
    const owner = "authored:native"
    const recipe = "button:native"
    const submit = 'submit:native:[["intent","archive"]]'
    assert.deepEqual(native.allow, [owner, recipe, submit])
    assert.deepEqual(native.enter, native.allow)
    assert.deepEqual(native["prevent-default"], [owner, recipe])
    assert.deepEqual(native["prevent-base"], [owner, submit])
    assert.equal(initial.link.tag, "A")
    assert.equal(initial.link.role, "button")
    assert.deepEqual(activation.link.Space, { events: ["button:link"], hash: "" })
    assert.deepEqual(activation.link.Enter, { events: ["authored:link", "button:link"], hash: "#destination" })
    assert.deepEqual(activation.link.click, activation.link.Enter)
    assert.deepEqual(activation.link.blockedSpace, { events: [], hash: "" })
    assert.equal(initial.custom.tag, "SPAN")
    assert.equal(initial.custom.renderDisabled, "false")
    for (const gesture of ["Space", "Enter", "click"]) {
      assert.deepEqual(activation.custom[gesture], { events: ["button:custom"], hash: "" })
    }
    assert.equal(disabled.link.ariaDisabled, "true")
    assert.equal(disabled.link.tabIndex, 0)
    assert.deepEqual(disabled.linkEnter, { events: [], hash: "" })
    assert.deepEqual(disabled.linkClick, { events: ["authored:link"], hash: "" })
    assert.equal(disabled.custom.renderDisabled, "true")
    assert.equal(disabled.custom.tabIndex, -1)
    scenarios.push({ style, mode, initial, native, updated, activation, disabled })
    await page.close()
  }
  const inputs = [
    "upstream/base/button.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/button-render-root.html", "reference/button-render-root.tsx", "reference/capture-button-render-root.mjs",
    "reference/node_modules/@base-ui/react/button/Button.mjs",
    "reference/node_modules/@base-ui/react/internals/useRenderElement.mjs",
    "reference/node_modules/@base-ui/react/internals/use-button/useButton.mjs",
    "reference/node_modules/@base-ui/react/merge-props/mergeProps.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(inputs.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(root, "..", file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(root, "../tests/fixtures/button-render-root-browser.json"),
    JSON.stringify({ browser: await browser.version(), sources, scenarios }, null, 2) + "\n")
  if (executable) {
    const nativeFiles = [
      "Cargo.lock", "examples/button_render_root.rs", "src/button/skin.rs", "tools/capture_button_uia_names.ps1",
    ]
    const nativeSources = Object.fromEntries(await Promise.all(nativeFiles.map(async file => [
      file, createHash("sha256").update(await fs.readFile(path.join(root, "..", file))).digest("hex"),
    ])))
    const nativeExecutable = createHash("sha256").update(await fs.readFile(executable)).digest("hex")
    await fs.writeFile(path.join(root, "../artifacts/button-uia-names.json"),
      JSON.stringify({ browser: browser.version(), sources, nativeSources, nativeExecutable, profiles: uia }, null, 2) + "\n")
    console.log("12 authored Button names agree with Windows UI Automation")
  }
  console.log("Official Button authored roots captured")
} finally {
  await browser?.close()
  await server.close()
}
