import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
import path from "node:path"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const repo = path.join(root, "..")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["select-item-content.html"] },
  server: { host: "127.0.0.1", port: 4332, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  })
  const reports = []
  await fs.mkdir(path.join(repo, "artifacts"), { recursive: true })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"])
    for (const native of [false, true]) for (const aligned of [false, true]) {
      const page = await browser.newPage({ viewport: { width: 480, height: 410 } })
      const errors = []
      page.on("pageerror", error => errors.push(error.message))
      const url = new URL("http://127.0.0.1:4332/select-item-content.html")
      url.searchParams.set("mode", mode)
      url.searchParams.set("style", style)
      if (native) url.searchParams.set("native", "")
      if (aligned) url.searchParams.set("aligned", "")
      await page.goto(url.toString())
      await page.addStyleTag({ content: "* { transition-duration: 0s !important; animation-duration: 0s !important; }" })
      await page.evaluate(() => document.fonts.ready)
      const trigger = page.getByTestId("trigger")
      const banana = page.getByTestId("banana")
      const green = page.getByTestId("green")
      const label = page.getByTestId("green-label")
      const reopen = async () => {
        await trigger.focus()
        await page.keyboard.press("ArrowDown")
        await green.waitFor()
        await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
      }
      const state = async () => ({
        value: await page.getByTestId("value").textContent(),
        open: (await trigger.getAttribute("aria-expanded")) === "true",
        counts: (await page.getByTestId("counts").textContent()).split(",").map(Number),
      })
      const stateWithVetoes = async () => ({
        ...await state(),
        vetoes: Number(await page.getByTestId("vetoes").textContent()),
      })
      const dragBetween = async (start, end) => {
        const source = await start.boundingBox()
        const destination = await end.boundingBox()
        await page.mouse.move(source.x + source.width / 2, source.y + source.height / 2)
        await page.mouse.down()
        await page.mouse.move(destination.x + destination.width / 2, destination.y + destination.height / 2, {steps: 8})
      }
      const item = () => green.evaluate(el => ({
        tag: el.tagName,
        type: el.getAttribute("type"),
        role: el.getAttribute("role"),
        slot: el.getAttribute("data-slot"),
        nativeDisabled: el.matches(":disabled"),
        ariaDisabled: el.getAttribute("aria-disabled"),
        pointerEvents: getComputedStyle(el).pointerEvents,
        focused: document.activeElement === el,
        flags: ["selected", "highlighted", "disabled"].filter(name => el.hasAttribute("data-" + name)),
      }))
      const measure = () => green.evaluate(el => {
        const rect = el.getBoundingClientRect()
        const box = node => {
          const { x, y, width, height } = node.getBoundingClientRect()
          return [x - rect.x, y - rect.y, width, height]
        }
        return Object.fromEntries([
          ["root", el], ["body", el.firstElementChild],
          ...["icon", "green-label", "trailing", "compact"].map(name => [name, el.querySelector("[data-testid=" + name + "]")]),
        ].map(([name, node]) => [name, box(node)]))
      })
      await reopen()
      const layout = await measure()
      const initial = await item()
      await page.keyboard.press("End")
      const focused = await item()
      await page.screenshot({ path: path.join(repo, "artifacts", ["browser-select-item", style, mode, native, aligned].join("-") + ".png") })
      await page.keyboard.down("Space")
      const down = await state()
      await page.keyboard.up("Space")
      assert.deepEqual(await state(), down)
      assert.deepEqual(down, {value:"Green Apple", open:false, counts:[1,0]})
      await reopen()
      const selected = await item()
      const alignment = await label.evaluate(el => {
        const body = el.parentElement.getBoundingClientRect()
        const value = document.querySelector("[data-testid=value]").getBoundingClientRect()
        return [body.x - value.x, body.y + body.height / 2 - value.y - value.height / 2]
      })
      await page.keyboard.press("Home")
      await page.keyboard.press("Enter")
      await reopen()
      await page.getByTestId("stop").evaluate(node => node.click())
      await label.click()
      const stopped = await state()
      assert.deepEqual(stopped, {value:"Banana", open:true, counts:[2,1]})
      await page.getByTestId("stop").evaluate(node => node.click())
      await label.click()
      const picked = await state()
      assert.deepEqual(picked, {value:"Green Apple", open:false, counts:[3,2]})
      await reopen()
      await page.getByTestId("disable").evaluate(node => node.click())
      await page.keyboard.press("End")
      const disabled = await item()
      await page.keyboard.press("Space")
      assert.deepEqual(await state(), {...picked, open:true})
      assert.equal(disabled.focused, true)
      assert.equal(disabled.pointerEvents, "none")
      assert.equal(disabled.nativeDisabled, false)
      assert.equal(disabled.ariaDisabled, "true")
      await page.getByTestId("disable").evaluate(node => node.click())
      await dragBetween(label, banana)
      const dragHeld = await state()
      assert.deepEqual(dragHeld, {...picked, open:true})
      await page.mouse.up()
      const dragReleased = await state()
      assert.deepEqual(dragReleased, {value:"Banana", open:false, counts:[4,2]})
      await reopen()
      await page.getByTestId("veto").evaluate(node => node.click())
      await label.click()
      const vetoed = await stateWithVetoes()
      assert.deepEqual(vetoed, {value:"Banana", open:true, counts:[4,3], vetoes:1})
      await page.getByTestId("veto").evaluate(node => node.click())
      await label.click()
      const afterVeto = await stateWithVetoes()
      assert.deepEqual(afterVeto, {value:"Green Apple", open:false, counts:[5,4], vetoes:1})
      await reopen()
      await page.keyboard.press("Home")
      await page.keyboard.press("Enter")
      await reopen()
      await page.getByTestId("veto").evaluate(node => node.click())
      await dragBetween(banana, label)
      await page.mouse.up()
      const dragVetoed = await stateWithVetoes()
      assert.deepEqual(dragVetoed, {value:"Banana", open:true, counts:[6,4], vetoes:2})
      await page.getByTestId("veto").evaluate(node => node.click())
      await dragBetween(banana, label)
      await page.mouse.up()
      const dragAfterVeto = await stateWithVetoes()
      assert.deepEqual(dragAfterVeto, {value:"Green Apple", open:false, counts:[7,4], vetoes:2})
      assert.deepEqual(errors, [])
      reports.push({style, mode, native, aligned, layout, initial, focused, selected, disabled, alignment,
        down, stopped, picked, dragHeld, dragReleased, vetoed, afterVeto, dragVetoed, dragAfterVeto})
      await page.close()
    }
  const files = [
    "upstream/base/select.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "reference/node_modules/@base-ui/react/select/item/SelectItem.mjs",
    "reference/node_modules/@base-ui/react/select/item-text/SelectItemText.mjs",
    "reference/node_modules/@base-ui/react/internals/use-button/useButton.mjs",
    "reference/select-item-content.html", "reference/select-item-content.tsx",
    "reference/capture-select-item-content.mjs",
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])))
  await fs.writeFile(path.join(repo, "tests/fixtures/select-item-content-browser.json"),
    JSON.stringify({browser:await browser.version(), sources, reports}, null, 2) + "\n")
  console.log(reports.length, "official rich Select item scenes captured")
} finally {
  await browser?.close()
  await server.close()
}
