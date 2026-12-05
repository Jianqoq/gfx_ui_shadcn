import assert from "node:assert/strict"

const cases = [
  "hold", "transfer", "transfer-repeat", "blur-return", "blur-return-repeat", "typing",
  "typing-transfer-repeat", "typing-after-press", "typing-timeout-repeat",
  "disable", "disable-enable", "disabled-held", "readonly", "enter",
]
const startsOutside = new Set(["transfer", "transfer-repeat", "typing-transfer-repeat"])
const returnsToTrigger = new Set(["blur-return", "blur-return-repeat"])
const startsTyping = new Set(["typing", "typing-timeout-repeat"])
const repeatsAfterChange = new Set([
  "transfer-repeat", "blur-return-repeat", "typing-transfer-repeat", "typing-after-press", "typing-timeout-repeat",
])
const opensOnRelease = new Set([
  "hold", "transfer-repeat", "blur-return-repeat", "typing-after-press", "typing-timeout-repeat", "enter",
])
const customOpensOnRelease = new Set([
  "transfer", "blur-return", "typing", "typing-transfer-repeat", "disable-enable", "disabled-held",
])

export async function captureSpace(browser, url, style, mode, native) {
  const page = await browser.newPage({ viewport: { width: 500, height: 180 } })
  const errors = []
  page.on("pageerror", error => errors.push(error.message))
  const phases = []
  try {
    for (const name of cases) {
      const query = new URLSearchParams({ style, mode, space: "1" })
      if (native) query.set("native", "1")
      if (name === "disabled-held") query.set("disabled", "1")
      await page.goto(url + "?" + query)
      const trigger = page.getByTestId("subject")
      const before = page.getByTestId("before")
      const click = id => page.getByTestId(id).evaluate(node => node.click())
      const expanded = async () => (await trigger.getAttribute("aria-expanded")) === "true"
      const pressed = () => trigger.evaluate(node => node.matches(":active"))
      const typeahead = async () => {
        // Focus schedules the hidden collection mount. Give it a paint before the first letter.
        await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
        await page.keyboard.press("g")
        if (name === "typing-after-press") {
          // The initial Space can leave a leading blank in the closed search buffer.
          await page.keyboard.press("g")
        }
        await trigger.getByText("Green Apple").waitFor({ timeout: 4000 })
      }
      await trigger.waitFor()
      if (startsOutside.has(name) || (name === "disabled-held" && native)) {
        await before.focus()
      } else {
        await trigger.evaluate(node => node.focus())
      }
      if (startsTyping.has(name)) await typeahead()
      if (name === "readonly") await click("readonly")
      const key = name === "enter" ? "Enter" : "Space"
      await page.keyboard.down(key)
      if (name === "hold") await page.keyboard.down(key)
      const down = await expanded()
      const active = await pressed()
      if (startsOutside.has(name) || returnsToTrigger.has(name)) {
        if (returnsToTrigger.has(name)) await before.focus()
        await trigger.focus()
      }
      if (name === "typing-transfer-repeat" || name === "typing-after-press") await typeahead()
      if (name === "typing-timeout-repeat") await page.waitForTimeout(820)
      let repeated
      if (repeatsAfterChange.has(name)) {
        await page.keyboard.down("Space")
        repeated = { expanded: await expanded(), active: await pressed() }
        assert.equal(repeated.expanded, false, name)
        assert.equal(repeated.active, native && name !== "typing-transfer-repeat", name)
      }
      if (name === "disable" || name === "disable-enable") await click("disable")
      if (name === "disable-enable" || name === "disabled-held") {
        await click("enable")
        await trigger.focus()
      }
      await page.keyboard.up(key)
      const up = await expanded()
      assert.equal(down, name === "enter", name)
      assert.equal(up, opensOnRelease.has(name) || (!native && customOpensOnRelease.has(name)), name)
      phases.push({ name, down, active, repeated, up })
    }
    assert.deepEqual(errors, [])
    return { style, mode, native, phases }
  } finally {
    await page.close()
  }
}
