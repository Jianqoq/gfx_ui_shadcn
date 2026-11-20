// The installed Base UI may render a hidden input after the trigger. Verify its actual
// topology along with the connected geometry instead of inferring selectors from JSX.
import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import fs from "node:fs/promises"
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
  cacheDir: path.join(artifacts, ".vite-button-group-select"),
  optimizeDeps: { entries: [path.join(root, "button-group-select.html")] },
  server: { port: 4343, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 520, height: 580 } })
  if (capture) await fs.mkdir(artifacts, { recursive: true })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const orientation of ["horizontal", "vertical"]) {
    await page.goto("http://127.0.0.1:4343/button-group-select.html?" + new URLSearchParams({ style, mode, orientation }))
    await page.locator("[data-group=pair]").waitFor()
    await page.evaluate(() => document.fonts.ready)
    const groups = await page.locator("[data-group]").evaluateAll(groups => groups.map(group => {
      const origin = group.getBoundingClientRect()
      const members = Array.from(group.querySelectorAll(":scope > [data-member]"), item => {
        const box = item.getBoundingClientRect()
        const css = getComputedStyle(item)
        return {
          name: item.dataset.member,
          bounds: [box.x - origin.x, box.y - origin.y, box.width, box.height],
          radii: [css.borderTopLeftRadius, css.borderTopRightRadius, css.borderBottomRightRadius, css.borderBottomLeftRadius].map(parseFloat),
          borders: [css.borderTopWidth, css.borderRightWidth, css.borderBottomWidth, css.borderLeftWidth].map(parseFloat),
        }
      })
      return {
        name: group.dataset.group,
        topology: Array.from(group.children, child => [child.localName, child.dataset.slot ?? null, child.getAttribute("aria-hidden")]),
        members,
      }
    }))
    const [first, middle, last, single, pair] = groups
    const seam = orientation === "vertical" ? 0 : 3
    const startCorners = orientation === "vertical" ? [0, 1] : [0, 3]
    const endCorners = orientation === "vertical" ? [2, 3] : [1, 2]
    for (const group of groups) {
      const triggers = group.topology.filter(([, slot]) => slot === "select-trigger")
      const formFields = group.topology.filter(([, , hidden]) => hidden === "true")
      assert.equal(formFields.length, triggers.length)
      assert.ok(formFields.every(([tag, slot]) => tag === "input" && slot === null))
      group.members.forEach((member, index) => {
        assert.equal(member.borders[seam], index === 0 ? 1 : 0)
        for (const corner of startCorners) assert.equal(member.radii[corner] > 0, index === 0)
        for (const corner of endCorners) assert.equal(member.radii[corner] > 0, index === group.members.length - 1 || (style === "nova" && member.name === "middle"))
      })
    }
    assert.equal(last.members[1].bounds[2], 128)
    assert.equal(pair.members[0].bounds[2], 128)
    assert.ok(pair.members[1].bounds[2] < pair.members[0].bounds[2])
    if (orientation === "horizontal") {
      assert.ok(first.members[0].bounds[2] < last.members[1].bounds[2])
      assert.ok(middle.members[1].bounds[2] < last.members[1].bounds[2])
    }
    assert.deepEqual(single.topology.at(-1), ["input", null, "true"])
    assert.deepEqual(pair.topology.at(-1), ["input", null, "true"])
    const formEntries = await page.locator("form").evaluate(form => Array.from(new FormData(form)))
    assert.deepEqual(formEntries, ["middle", "last", "single", "pair-first", "pair-last"].map(name => [name, "usd"]))
    if (capture) await page.screenshot({ path: path.join(artifacts, "browser-button-group-select-" + style + "-" + mode + "-" + orientation + ".png") })
    const trigger = page.locator("[data-member=pair-last]")
    await trigger.focus()
    await page.keyboard.press("Enter")
    await page.getByRole("listbox").waitFor()
    assert.equal(await trigger.getAttribute("aria-expanded"), "true")
    await page.keyboard.press("End")
    await page.getByRole("option", {name:"EUR"}).and(page.locator("[data-highlighted]")).waitFor({timeout:3000})
    await page.keyboard.press("Enter")
    await page.waitForFunction(() => {
      const trigger = document.querySelector("[data-member=pair-last]")
      return trigger.getAttribute("aria-expanded") === "false"
        && trigger.querySelector("[data-slot=select-value]").textContent === "EUR"
        && document.activeElement === trigger
    }, undefined, { timeout: 3000 })
    assert.equal(await page.locator("form").evaluate(form => new FormData(form).get("pair-last")), "eur")
    profiles.push({ style, mode, orientation, groups })
  }
  const sources = {}
  for (const file of ["upstream/base/button-group.tsx", "upstream/base/select.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css", "reference/package-lock.json"]) {
    sources[file] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", file))).digest("hex")
  }
  await fs.writeFile(path.resolve(root, "../tests/fixtures/button-group-select-browser.json"), JSON.stringify({ sources, profiles }, null, 2) + "\n")
  console.log("ButtonGroup Select:", profiles.length, "profiles,", profiles.length * 5, "browser groups")
} finally {
  await browser?.close()
  await server.close()
}
