import assert from "node:assert/strict"

export async function captureMotion(page, base, style, mode) {
  await page.goto(`${base}/menubar.html?style=${style}&mode=${mode}`)
  await page.getByTestId("bar").waitFor()
  await page.evaluate(() => document.fonts.ready)
  await page.getByTestId("file").focus()
  const phases = []
  for (const [phase, id, key] of [
    ["enter", "file-menu", "ArrowDown"],
    ["enter", "export-menu", "ArrowRight"],
    ["exit", "export-menu", "Escape"],
    ["exit", "file-menu", "Escape"],
  ]) {
    if (id === "export-menu" && phase === "enter") await page.keyboard.press("End")
    await page.keyboard.press(key)
    // Chromium removes the closed popup when the animation finishes. Sample the fading
    // popup before that boundary, then verify removal separately.
    const times = phase === "enter" ? [0, 50, 100] : [0, 50]
    const result = await page.getByTestId(id).evaluate((node, { phase, times }) => {
      const css = getComputedStyle(node)
      const animation = node.getAnimations().find(item => item.animationName === phase)
      if (!animation) throw Error(`Missing ${phase} animation on ${node.dataset.testid}`)
      animation.pause()
      const duration = animation.effect.getTiming().duration
      const easing = css.animationTimingFunction
      const side = node.dataset.side
      const frames = times.map(ms => {
        animation.currentTime = ms
        const { x, y, width, height } = node.getBoundingClientRect()
        const { a, d, e, f } = new DOMMatrixReadOnly(css.transform)
        return { ms, x, y, width, height, opacity: Number(css.opacity),
          translate: [e, f], scale: [a, d], origin: css.transformOrigin }
      })
      animation.finish()
      return { duration, easing, side, frames }
    }, { phase, times })
    assert.equal(result.duration, 100)
    assert.equal(result.easing, "ease")
    if (phase === "exit") {
      assert(result.frames.every(frame => frame.translate.every(offset => Math.abs(offset) < 0.001)))
    }
    phases.push({ phase, id, ...result })
    if (phase === "exit") await page.getByTestId(id).waitFor({ state: "hidden" })
  }
  return { style, mode, phases }
}
