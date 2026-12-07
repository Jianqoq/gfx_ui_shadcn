export async function captureRailHold(page, kind) {
  const vertical = kind === "vertical"
  const pre = page.getByTestId("block").locator("pre")
  await pre.waitFor()
  const box = await pre.boundingBox()
  const button = [box.x + box.width - 5, box.y + box.height - 5]
  const outside = [box.x + box.width / 2, box.y + box.height / 2]
  const offset = () => pre.evaluate((e, vertical) => vertical ? e.scrollTop : e.scrollLeft, vertical)
  const shiftPointer = ([x, y], along, across) => vertical ? [x - across, y + along] : [x + along, y + across]
  const expectOffset = async (expected, step) => {
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    const actual = await offset()
    if (Math.abs(actual - expected) > 1) throw Error(step + ": " + actual + ", expected " + expected)
    return actual
  }
  const reach = async target => {
    await page.waitForFunction(({ vertical, target }) => {
      const e = document.querySelector("pre")
      return (vertical ? e.scrollTop : e.scrollLeft) >= target
    }, { vertical, target }, { timeout: 2000 })
    return offset()
  }
  await page.mouse.move(...button)
  await page.mouse.down()
  let first, repeated, paused, resumed
  try {
    first = await reach(39)
    if (first > 40) throw Error(`Button's initial step exceeded 40 px: ${first}`)
    repeated = await reach(100)
    await page.mouse.move(...outside)
    await page.waitForTimeout(130)
    paused = await offset()
    await page.waitForTimeout(140)
    if (await offset() !== paused) throw Error("Pointer leaving the button did not pause the hold")
    await page.mouse.move(...button)
    resumed = await reach(paused + 60)
  } finally {
    await page.mouse.up()
  }
  await page.waitForTimeout(130)
  const released = await offset()
  await page.waitForTimeout(150)
  const settled = await offset()
  if (released !== settled) throw Error("Scrollbar still moved after release")

  const reset = () => pre.evaluate(e => e.scrollTo({ left: 0, top: 0, behavior: "instant" }))
  await reset()
  await page.mouse.move(...button)
  await page.mouse.down()
  try {
    // Allow Chromium to process the initial pointer down before releasing it.
    await reach(2)
  } finally {
    await page.mouse.up()
  }
  const clickInFlight = await offset()
  if (!(clickInFlight >= 2 && clickInFlight < 39)) throw Error("A short click did not ease")
  await page.waitForTimeout(350)
  const clickSettled = await offset()
  if (clickSettled < 39 || clickSettled > 40) throw Error("A short press kept repeating")

  await reset()
  const track = vertical ? [button[0], box.y + box.height * 0.75] : [box.x + box.width * 0.75, button[1]]
  const { trackPage, trackMaximum } = await pre.evaluate((e, vertical) => {
    const view = vertical ? e.clientHeight : e.clientWidth
    return { trackPage: view * 0.875, trackMaximum: (vertical ? e.scrollHeight : e.scrollWidth) - view }
  }, vertical)
  await page.mouse.move(...track)
  await page.mouse.down()
  let trackSettled
  try {
    await reach(trackPage + 10)
    const deadline = performance.now() + 2500
    trackSettled = await offset()
    for (;;) {
      await page.waitForTimeout(150)
      const next = await offset()
      if (next === trackSettled) break
      if (performance.now() > deadline) throw Error("Held track did not stop at the thumb")
      trackSettled = next
    }
    if (trackSettled >= trackMaximum) throw Error("Track hold overscrolled its thumb")
  } finally {
    await page.mouse.up()
  }
  await page.waitForTimeout(160)
  if (await offset() !== trackSettled) throw Error("Track hold moved after release")

  await reset()
  // Chromium's thin track starts 10px in with a minimum-length thumb.
  const thumb = vertical ? [button[0], box.y + 14] : [box.x + 14, button[1]]
  const motion = vertical ? 45 : 90
  const position = shiftPointer(thumb, motion, 0)
  const gutter = shiftPointer(thumb, motion, 80)
  const away = shiftPointer(thumb, motion, 88)
  const origin = await offset()
  await page.mouse.move(...thumb)
  await page.mouse.down()
  let moved, near, snapped, returned
  try {
    await page.mouse.move(...position)
    moved = await reach(origin + 10)
    await page.mouse.move(...gutter)
    near = await expectOffset(moved, "Drag inside gutter")
    await page.mouse.move(...away)
    snapped = await expectOffset(origin, "Drag outside gutter")
    await page.mouse.move(...position)
    returned = await expectOffset(moved, "Drag returning to rail")
    await page.mouse.move(...away)
    await expectOffset(origin, "Drag leaving before release")
  } finally {
    await page.mouse.up()
  }
  await page.mouse.move(...position)
  const thumbReleased = await expectOffset(origin, "Pointer moved after release outside rail")
  const thumbSnap = { origin, moved, near, snapped, returned, released: thumbReleased }

  const shiftOrigin = await offset()
  await page.mouse.move(...track)
  await page.keyboard.down("Shift")
  await page.mouse.down()
  let shiftJump, shiftDragged, shiftSnapped, shiftReturned
  try {
    shiftJump = await reach(trackMaximum / 2)
    await page.keyboard.up("Shift")
    await page.waitForTimeout(310)
    if (await offset() !== shiftJump) throw Error("Shift click started auto-repeat")
    const next = shiftPointer(track, 8, 0)
    await page.mouse.move(...next)
    shiftDragged = await reach(shiftJump + 5)
    if (shiftDragged >= trackMaximum) throw Error("Shift drag overshot the track")
    await page.mouse.move(...shiftPointer(next, 0, 100))
    shiftSnapped = await expectOffset(shiftOrigin, "Shift drag outside gutter")
    await page.mouse.move(...next)
    shiftReturned = await expectOffset(shiftDragged, "Shift drag returning to rail")
  } finally {
    await page.mouse.up()
    await page.keyboard.up("Shift")
  }
  await page.waitForTimeout(180)
  if (await offset() !== shiftReturned) throw Error("Shift drag moved after release")

  await reset()
  await page.mouse.move(...button)
  await page.keyboard.down("Shift")
  await page.mouse.down()
  let shiftButton
  try {
    await reach(39)
    await page.keyboard.up("Shift")
    await page.waitForTimeout(310)
    shiftButton = await offset()
    if (shiftButton !== 40) throw Error("Shift held on a button should produce one step")
  } finally {
    await page.mouse.up()
    await page.keyboard.up("Shift")
  }
  const before = vertical ? [button[0], box.y + 5] : [box.x + 5, button[1]]
  const rapid = {}
  for (const reverse of [false, true]) {
    await reset()
    await page.mouse.move(...button)
    await page.mouse.down()
    await reach(2)
    await page.mouse.up()
    if (reverse) await page.mouse.move(...before)
    const approach = await reach(10)
    await page.mouse.down()
    await page.mouse.up()
    const phase = await pre.evaluate((el, { vertical, reverse, approach }) => new Promise((resolve, reject) => {
      const end = performance.now() + 420
      let peak = approach
      let returned = false
      function frame() {
        const offset = vertical ? el.scrollTop : el.scrollLeft
        peak = Math.max(peak, offset)
        returned ||= offset < peak - 1
        const settled = reverse ? offset <= 1 : offset >= 79
        if (settled) {
          if (reverse && (!returned || peak <= approach + 1)) {
            reject(Error("Reverse press lost forward motion: " + peak + " from " + approach))
          } else {
            resolve({ approach, peak, returned, settled: offset })
          }
        } else if (performance.now() > end) {
          reject(Error("Rapid press failed to settle at offset " + offset))
        } else {
          requestAnimationFrame(frame)
        }
      }
      requestAnimationFrame(frame)
    }), { vertical, reverse, approach })
    await page.waitForTimeout(80)
    rapid[reverse ? "reverse" : "forward"] = {
      ...phase,
      settled: await expectOffset(reverse ? 0 : 80, "Rapid press settled"),
    }
  }
  return { first, repeated, paused, resumed, released, settled, clickInFlight, clickSettled,
    trackSettled, trackPage, trackMaximum, shiftJump, shiftDragged, shiftButton, thumbSnap,
    shiftOrigin, shiftSnapped, shiftReturned, rapid }
}
