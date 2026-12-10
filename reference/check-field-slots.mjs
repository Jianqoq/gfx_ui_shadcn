import fs from "node:fs/promises"
import path from "node:path"
import assert from "node:assert/strict"
import { chromium } from "playwright-core"
import { createServer } from "vite"
import "./generate.mjs"

const root = import.meta.dirname
const server = await createServer({
  root,
  configLoader: "native",
  cacheDir: path.resolve(root, "../artifacts/field-slots-vite"),
  optimizeDeps: { entries: ["field-slots.tsx"] },
  server: { host: "127.0.0.1", port: 4236, strictPort: true },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: false,
  })
  const page = await browser.newPage({ viewport: { width: 460, height: 460 } })
  await page.goto("http://127.0.0.1:4236/field-slots.html")
  await page.waitForFunction(() => typeof window.setFieldSlotPhase === "function")
  const states = []
  for (const phase of [0, 1, 2]) {
    await page.evaluate((phase) => window.setFieldSlotPhase(phase), phase)
    await page.locator(`[data-phase="${phase}"]`).waitFor()
    await page.evaluate(async () => {
      await document.fonts.ready
      await new Promise((settled) => requestAnimationFrame(() => requestAnimationFrame(settled)))
    })
    states.push(await page.evaluate(() => {
      const part = (name) => document.querySelector(`[data-testid="${name}"]`)
      const field = part("field")
      const legend = part("legend")
      const separator = part("separator")
      const before = part("before").getBoundingClientRect()
      const after = part("after").getBoundingClientRect()
      const names = ["fieldset", "legend", "group", "field", "label",
        "title", "content", "description", "separator", "error"]
      const slots = Object.fromEntries(names.map((name) => [name, part(name)?.getAttribute("data-slot") ?? null]))
      slots.separatorContent = separator.lastElementChild?.getAttribute("data-slot") === "field-separator-content"
        ? "field-separator-content"
        : null
      return {
        slots,
        orientation: field.getAttribute("data-orientation"),
        invalid: field.getAttribute("data-invalid"),
        disabled: field.getAttribute("data-disabled"),
        legendVariant: legend?.getAttribute("data-variant") ?? null,
        separatorContent: separator.getAttribute("data-content"),
        gapWithoutError: part("error") ? null : after.top - before.bottom,
      }
    }))
  }

  const output = path.resolve(root, "../tests/fixtures/field-slots-browser.json")
  const descriptionSpacing = []
  const spacingCases = [
    { step: "last", legend: false, error: false, trailing: false },
    { step: "penultimate", legend: false, error: true, trailing: false },
    { step: "middle", legend: false, error: true, trailing: true },
    { step: "legend-middle", legend: true, error: true, trailing: true },
    { step: "legend-penultimate", legend: true, error: true, trailing: false },
    { step: "legend-last", legend: true, error: false, trailing: false },
  ]
  for (const style of ["nova", "vega"]) {
    await page.goto(`http://127.0.0.1:4236/field-slots.html?style=${style}`)
    await page.waitForFunction(() => typeof window.setFieldDescriptionSpacing === "function")
    for (const scenario of spacingCases) {
      await page.evaluate((scenario) => window.setFieldDescriptionSpacing(scenario), scenario)
      await page.locator(`[data-step="${scenario.step}"]`).waitFor()
      const geometry = await page.getByTestId("spacing-description").evaluate((node) => {
        const fieldsetHelp = document.querySelector('[data-testid="fieldset-description"]')
        const legend = document.querySelector('[data-testid="spacing-legend"]')
        return {
          marginTop: parseFloat(getComputedStyle(node).marginTop),
          gap: node.getBoundingClientRect().top - node.previousElementSibling.getBoundingClientRect().bottom,
          fieldsetGap: fieldsetHelp.getBoundingClientRect().top - legend.getBoundingClientRect().bottom,
        }
      })
      descriptionSpacing.push({ style, ...scenario, ...geometry })
    }
  }
  await page.setViewportSize({ width: 560, height: 300 })
  const descriptionLinks = []
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto(`http://127.0.0.1:4236/field-slots.html?scene=links&style=${style}&mode=${mode}`)
    const direct = page.getByTestId("link-direct")
    const nested = page.getByTestId("link-nested")
    const status = page.getByTestId("link-status")
    const read = link => link.evaluate(node => {
      const css = getComputedStyle(node)
      return { decoration: css.textDecorationLine, offset: css.textUnderlineOffset, color: css.color }
    })
    await direct.waitFor()
    await page.mouse.move(520, 280)
    const rest = await read(direct)
    const nestedRest = await read(nested)
    assert.equal(rest.decoration, "underline")
    assert.equal(rest.offset, "4px")
    assert.equal(nestedRest.decoration, "none")
    await direct.hover()
    const hover = await read(direct)
    assert.equal(hover.color, "rgb(37, 99, 235)")
    await nested.hover()
    assert.deepEqual(await read(nested), nestedRest)
    await direct.hover()
    await page.getByTestId("description-links").evaluate(node => node.style.setProperty("--primary", "rgb(0, 142, 88)"))
    const recolor = await read(direct)
    assert.equal(recolor.color, "rgb(0, 142, 88)")
    await direct.click()
    assert.equal(await status.textContent(), "#direct · 1")
    await page.keyboard.press("Space")
    assert.equal(await status.textContent(), "#direct · 1")
    await page.keyboard.press("Enter")
    assert.equal(await status.textContent(), "#direct · 2")
    await page.keyboard.press("Tab")
    assert.ok(await nested.evaluate(node => document.activeElement === node))
    descriptionLinks.push({ style, mode, rest, nestedRest, hover, recolor, pointer: true,
      enter: true, spaceIgnored: true, tabOrder: true })
  }
  await fs.writeFile(output, JSON.stringify({
    browser: browser.version(), states, descriptionSpacing, descriptionLinks,
  }, null, 2) + "\n")
  console.log(`Captured ${states.length} source, ${descriptionSpacing.length} spacing and ${descriptionLinks.length} link profiles`)
} finally {
  await browser?.close()
  await server.close()
}
