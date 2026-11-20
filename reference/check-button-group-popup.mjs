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
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-button-group-popup"),
  optimizeDeps: { entries: [path.join(root, "button-group-popup.html")] },
  server: { port: 4346, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  const page = await browser.newPage({ viewport: {width: 520, height: 480}, reducedMotion: "reduce" })
  if (capture) await fs.mkdir(artifacts, { recursive: true })
  const profiles = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const orientation of ["horizontal", "vertical"]) {
    const variant = [style, mode, orientation].join("-")
    await page.goto("http://127.0.0.1:4346/button-group-popup.html?" + new URLSearchParams({style, mode, orientation}))
    await page.locator("[data-group=disabled]").waitFor()
    await page.evaluate(() => document.fonts.ready)
    const groups = await page.locator("[data-group]").evaluateAll(nodes => nodes.map(group => {
      const origin = group.getBoundingClientRect()
      const members = Array.from(group.children, member => {
        const b = member.getBoundingClientRect()
        const css = getComputedStyle(member)
        return {
          name: member.dataset.member,
          slot: member.dataset.slot,
          tag: member.localName,
          hasPopup: member.getAttribute("aria-haspopup"),
          expanded: member.getAttribute("aria-expanded"),
          bounds: [b.x - origin.x, b.y - origin.y, b.width, b.height],
          outline: [css.borderTopLeftRadius, css.borderTopRightRadius, css.borderBottomRightRadius, css.borderBottomLeftRadius,
            css.borderTopWidth, css.borderRightWidth, css.borderBottomWidth, css.borderLeftWidth].map(parseFloat),
        }
      })
      return {name: group.dataset.group, members}
    }))
    const [popover, menu, bare, disabled] = groups
    assert.equal(popover.members[1].slot, "popover-trigger")
    assert.equal(menu.members[1].slot, "dropdown-menu-trigger")
    assert.equal(bare.members[1].slot, "popover-trigger")
    assert.equal(disabled.members[0].slot, "popover-trigger")
    for (const group of groups) assert.ok(group.members.every(member => member.tag === "button"))
    const seam = orientation === "horizontal" ? 7 : 4
    const leading = orientation === "horizontal" ? [0, 3] : [0, 1]
    const trailing = orientation === "horizontal" ? [1, 2] : [2, 3]
    for (const {members} of groups) members.forEach((member, index) => {
      assert.equal(member.outline[seam], index === 0 ? 1 : 0)
      for (const corner of leading) assert.equal(member.outline[corner] > 0, index === 0)
      for (const corner of trailing) assert.equal(member.outline[corner] > 0, index === members.length - 1)
    })

    if (capture) await page.screenshot({path: path.join(artifacts, "browser-button-group-popup-" + variant + ".png")})
    const member = id => page.locator("[data-member=" + id + "]")
    const focus = async id => assert.equal(await member(id).evaluate(e => document.activeElement === e), true)
    const anchor = async name => {
      const trigger = name === "details" ? member("Details") : member("Menu")
      const popup = page.locator("[data-popup=" + name + "]")
      await popup.waitFor()
      await page.waitForFunction(name => {
        const popup = document.querySelector("[data-popup=" + name + "]")
        if (!popup) return false
        const css = getComputedStyle(popup)
        return css.transform === "none" && !popup.getAnimations().some(a => a.playState === "running")
      }, name)
      const b = await trigger.boundingBox()
      const c = await popup.boundingBox()
      const delta = [c.x - b.x, c.y - b.y - b.height]
      assert.ok(delta.every((value, index) => Math.abs(value - [0,4][index]) <= 0.51), JSON.stringify({variant, name, delta}))
      return delta
    }
    await page.keyboard.press("Tab")
    assert.equal(await page.locator("[data-group=popover] [data-member=Prev]").evaluate(e => document.activeElement === e), true)
    await page.keyboard.press("Tab")
    await focus("Details")
    assert.equal(await member("Details").evaluate(e => getComputedStyle(e).zIndex), "10")
    if (capture) {
      await page.waitForFunction(() => {
        const trigger = document.querySelector("[data-member=Details]")
        const css = getComputedStyle(trigger)
        return css.getPropertyValue("--tw-ring-shadow").includes("3px") &&
          !trigger.getAnimations().some(animation => animation.playState === "running")
      })
      await page.screenshot({path: path.join(artifacts, "browser-button-group-popup-" + variant + "-focus.png")})
    }
    await page.keyboard.press("Enter")
    const detailsAnchor = await anchor("details")
    assert.equal(await member("Details").getAttribute("aria-expanded"), "true")
    await page.keyboard.press("Escape")
    await page.waitForFunction(() => document.activeElement?.getAttribute("data-member") === "Details")
    await page.keyboard.press("Tab")
    await focus("Next")
    await page.keyboard.press("Tab")
    await focus("Follow")
    await page.keyboard.press("Tab")
    await focus("Menu")
    await page.keyboard.press("ArrowDown")
    const menuAnchor = await anchor("menu")
    await page.waitForFunction(() => document.activeElement?.textContent === "Profile")
    await page.keyboard.press("ArrowDown")
    await page.waitForFunction(() => document.activeElement?.textContent === "Settings")
    if (capture) await page.screenshot({path: path.join(artifacts, "browser-button-group-popup-" + variant + "-open.png")})
    await page.keyboard.press("Enter")
    await page.waitForFunction(() => document.activeElement?.getAttribute("data-member") === "Menu" && document.querySelector("[data-result]")?.textContent === "Settings")
    await page.keyboard.press("Tab")
    assert.equal(await page.locator("[data-group=bare] [data-member=Prev]").evaluate(e => document.activeElement === e), true)
    await page.keyboard.press("Tab")
    await focus("Bare")
    assert.equal(await member("Bare").evaluate(e => getComputedStyle(e).zIndex), "10")
    await page.keyboard.press("Enter")
    await page.locator("[data-popup=bare]").waitFor()
    await page.keyboard.press("Escape")
    await page.waitForFunction(() => document.activeElement?.getAttribute("data-member") === "Bare")
    assert.equal(await member("Locked").isDisabled(), true)
    await page.keyboard.press("Tab")
    await focus("End")
    profiles.push({style, mode, orientation, groups, detailsAnchor, menuAnchor})
  }
  const sources = {}
  for (const file of ["upstream/base/button-group.tsx", "upstream/base/popover.tsx", "upstream/base/dropdown-menu.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css", "reference/package-lock.json"]) {
    sources[file] = createHash("sha256").update(await fs.readFile(path.resolve(root, "..", file))).digest("hex")
  }
  const lines = ["{", '  "sources": ' + JSON.stringify(sources) + ",", '  "profiles": [']
  profiles.forEach(({groups, ...profile}, index) => {
    lines.push("    " + JSON.stringify(profile).slice(0,-1) + ',"groups":[')
    groups.forEach((group, row) => lines.push("      " + JSON.stringify(group) + (row < groups.length - 1 ? "," : "")))
    lines.push("    ]}" + (index < profiles.length - 1 ? "," : ""))
  })
  lines.push("  ]", "}", "")
  await fs.writeFile(path.resolve(root,"../tests/fixtures/button-group-popup-browser.json"), lines.join("\n"))
  console.log("ButtonGroup popup:", profiles.length, "profiles,", profiles.length * 4, "browser groups")
} finally {
  await browser?.close()
  await server.close()
}
