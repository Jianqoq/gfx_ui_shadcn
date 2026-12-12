import fs from "node:fs/promises"
import path from "node:path"
import "./generate.mjs"
import { createServer } from "vite"
import { chromium } from "playwright-core"

const root = import.meta.dirname
const repo = path.resolve(root, "..")
const artifacts = path.join(repo, "artifacts")
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"), server: { port: 4228, strictPort: true },
  optimizeDeps: { entries: ["questionnaire.html"] },
  resolve: { alias: {
    "@shadcn/react/questionnaire": path.join(repo, "upstream/shadcn-react-0.3.1/src/questionnaire/index.ts"),
  } },
})
function check(value, message) {
  if (!value) throw Error(message)
}
let browser
try {
  await fs.mkdir(artifacts, { recursive: true })
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  })
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) for (const width of [520, 720]) {
    const key = [style, mode, width].join("-")
    if (process.argv.length > 2 && !process.argv.slice(2).includes(key)) continue
    const page = await browser.newPage({ viewport: { width, height: 560 }, reducedMotion: "reduce" })
    const errors = []
    page.on("pageerror", error => errors.push(error.message))
    await page.goto("http://127.0.0.1:4228/questionnaire.html?" + new URLSearchParams({ style, mode }))
    const id = name => page.getByTestId(name)
    const input = name => id(name).locator("input")
    const states = []
    const save = async (phase, image = false) => {
      const state = await page.evaluate(async () => {
        await document.fonts.ready
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
        const form = document.querySelector("form")
        // Reduced motion alone leaves Tailwind transition-colors active. Wait for the same
        // committed color targets as the native example's Instant policy.
        await Promise.allSettled(form.getAnimations({ subtree: true }).map(animation => animation.finished))
        const boxes = Object.fromEntries(Array.from(form.querySelectorAll("[data-testid]")).filter(
          node => node.getClientRects().length
        ).map(node => {
          const { x, y, width, height } = node.getBoundingClientRect()
          return [node.dataset.testid, { x, y, width, height }]
        }))
        const focus = document.activeElement?.closest("[data-testid]")?.dataset?.testid ?? null
        const progress = form.querySelector('[data-testid="progress"]')
        if (progress.getAttribute("role") !== "progressbar" || progress.tabIndex >= 0) {
          throw Error("Expected a non-focusable progress bar")
        }
        const attribute = name => {
          const value = progress.getAttribute(name)
          return value === null ? null : Number(value)
        }
        return {
          boxes, focus, entries: Array.from(new FormData(form).entries()),
          draft: boxes.other ? form.querySelector('[data-testid="other"]').value : null,
          progress: {
            name: progress.getAttribute("aria-label"), text: progress.getAttribute("aria-valuetext"),
            value: attribute("aria-valuenow"), min: attribute("aria-valuemin"), max: attribute("aria-valuemax"),
          },
        }
      })
      states.push({ phase, ...state })
      if (image) await page.screenshot({ path: path.join(artifacts, "browser-questionnaire-" + key + "-" + phase + ".png") })
      return state
    }
    await id("market").waitFor()
    const first = await save("initial", true)
    check(!first.boxes.previous && !first.boxes.skip && !first.boxes.submit, key + " first actions")
    check(first.boxes.next.height === (width < 640 ? 44 : style === "nova" ? 32 : 36), key + " action height")
    await id("next").click()
    await id("execution-error").waitFor()
    check((await save("invalid", true)).focus === "market", key + " validation focus")
    const email = id("other")
    await email.fill("not-an-email")
    await id("next").click()
    check(!await email.evaluate(node => node.validity.valid), key + " invalid address")
    check((await save("invalid-email", true)).focus === "other", key + " type validation focus")
    await input("market").click()
    check(await email.evaluate(node => !node.form && !node.hasAttribute("name")), key + " inactive draft")
    await page.keyboard.press("b")
    check(await input("limit").isChecked(), key + " letter shortcut")
    await save("selected", true)
    await page.keyboard.press("Enter")
    await id("sizing").waitFor()
    check((await save("second")).focus === "sizing", key + " step focus")
    await page.keyboard.press("ArrowDown")
    check(await input("fixed").evaluate(node => node === document.activeElement) && !await input("fixed").isChecked(), key + " checkbox arrow focus")
    await input("fixed").click()
    await input("risk").click()
    const multi = await save("multiple", true)
    check(multi.entries.filter(([name]) => name === "sizing").length === 2, key + " multi entries")
    await id("previous").click()
    check(await input("limit").isChecked(), key + " retained answer")
    check(await email.inputValue() === "not-an-email", key + " preserved draft")
    await email.fill("broker@example.com")
    const valid = await save("valid-email", true)
    check(valid.entries[0][1] === "broker@example.com", key + " edited answer")
    await id("next").click()
    await id("previous").click()
    check(await email.inputValue() === "broker@example.com", key + " retained address")
    await input("limit").click()
    await id("next").click()
    check(await input("fixed").isChecked() && await input("risk").isChecked(), key + " retained multiple")
    await id("skip").click()
    await id("note").waitFor()
    check((await save("skipped", true)).entries.every(([name]) => name !== "sizing"), key + " skipped fields")
    await id("note").fill("Test the limit price")
    await page.keyboard.press("Control+Enter")
    const submitted = JSON.parse(await id("submitted").textContent())
    check(JSON.stringify(submitted) === JSON.stringify([["execution", "limit"], ["notes", "Test the limit price"]]), key + " submit payload")
    await id("questionnaire").evaluate(form => form.reset())
    await id("market").waitFor()
    check((await save("reset")).entries.length === 0, key + " reset payload")
    check(await email.evaluate(node =>
      node.value === "broker@example.com" && node.hasAttribute("data-empty") &&
      !node.hasAttribute("data-filled") && !node.form && !node.hasAttribute("name")
    ), key + " detached draft after reset")
    check(!errors.length, errors.join("\n"))
    await fs.writeFile(path.join(artifacts, "browser-questionnaire-" + key + ".json"), JSON.stringify(states, null, 2))
    console.log(key + ": " + states.length + " states")
    await page.close()
  }
} finally {
  await browser?.close()
  await server.close()
}
