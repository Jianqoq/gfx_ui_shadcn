export async function captureNestedSelection(page, kind) {
  const vertical = kind === "vertical"
  const pre = page.getByTestId("block").locator("pre")
  const box = await pre.evaluate((e, vertical) => {
    const main = e.closest("main")
    const outer = document.createElement("div")
    outer.id = "nested-scrollport"
    const width = vertical ? 500 : 461
    const height = vertical ? 165 : 150
    Object.assign(outer.style, {
      display: "flex", flexDirection: vertical ? "column" : "row",
      width: `${width}px`, height: `${height}px`, overflow: "auto",
      position: "absolute", inset: "0 auto auto 0", scrollbarWidth: "none",
    })
    const scene = document.createElement("div")
    Object.assign(scene.style, {
      width: `${width}px`, height: `${height}px`, position: "relative", flexShrink: "0",
    })
    const tail = document.createElement("div")
    Object.assign(tail.style, {
      width: vertical ? "1px" : "200px", height: vertical ? "200px" : "1px", flexShrink: "0",
    })
    main.before(outer)
    outer.append(scene, tail)
    scene.append(main)
    const { x, y } = e.getBoundingClientRect()
    return { x, y, span: vertical ? e.clientHeight : e.clientWidth }
  }, vertical)
  const point = distance => vertical ? [box.x + 48, box.y + distance] : [box.x + distance, box.y + 22]
  const read = () => pre.evaluate((e, vertical) => {
    const outer = document.querySelector("#nested-scrollport")
    const offset = e => vertical ? e.scrollTop : e.scrollLeft
    const maximum = e => vertical ? e.scrollHeight - e.clientHeight : e.scrollWidth - e.clientWidth
    return { inner: offset(e), innerMaximum: maximum(e), outer: offset(outer),
      outerMaximum: maximum(outer), selected: String(getSelection()) }
  }, vertical)
  await page.mouse.move(...point(30))
  await page.mouse.down()
  let center, end
  try {
    await page.mouse.move(...point(box.span / 2))
    center = await read()
    if (center.inner !== 0 || center.outer !== 0 || !center.selected) throw Error("Center drag moved a scrollport")
    await page.mouse.move(...point(box.span - 3))
    await page.waitForFunction(vertical => {
      const e = document.querySelector("pre")
      const outer = document.querySelector("#nested-scrollport")
      const done = e => vertical ? e.scrollTop === e.scrollHeight - e.clientHeight
        : e.scrollLeft === e.scrollWidth - e.clientWidth
      return done(e) && done(outer)
    }, vertical, { timeout: 3000 })
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    end = await read()
    if (end.outer !== 200 || end.selected.length <= center.selected.length) throw Error(JSON.stringify(end))
  } finally {
    await page.mouse.up()
  }
  const released = await read()
  await page.waitForTimeout(160)
  if (JSON.stringify(released) !== JSON.stringify(await read())) throw Error("Selection changed after release")
  return { center, end, released }
}
