// Exercise the pinned component's actual IntersectionObserver and public hook.
export async function captureVisibility(page) {
  const root = page.locator("[data-testid=root]");
  const viewport = "[data-testid=viewport]";
  const content = page.locator("[data-testid=content]");
  const shiftedRow = page.locator("[data-testid=row-m7]");
  const phases = [];

  const settle = () => page.evaluate(async () => {
    for (let i = 0; i < 4; i++) {
      await new Promise(resolve => requestAnimationFrame(resolve));
    }
  });
  async function command(name) {
    await settle();
    await page.evaluate(name => window.scrollerCommand(name), name);
  }
  async function resize(height, bottom) {
    await root.evaluate((node, height) => { node.style.height = height + "px"; }, height);
    await content.evaluate((node, bottom) => { node.style.paddingBottom = bottom + "px"; }, bottom);
  }
  async function shift(left, right) {
    await shiftedRow.evaluate((node, [left, right]) => {
      node.style.width = "40px";
      node.style.marginLeft = left + "px";
      node.style.marginRight = right + "px";
    }, [left, right]);
  }
  async function record(name, row, expected) {
    await settle();
    const snapshot = await page.evaluate(([selector, id]) => {
      const element = document.querySelector(selector);
      const row = element.querySelector("[data-testid=row-" + id + "]").getBoundingClientRect();
      return {
        scrollTop: element.scrollTop,
        scrollLeft: element.scrollLeft,
        clientLeft: element.clientLeft,
        clientWidth: element.clientWidth,
        clientHeight: element.clientHeight,
        visibility: window.scrollerState.visibility,
        row: [row.x, row.y, row.width, row.height],
      };
    }, [viewport, row]);
    const actual = [
      snapshot.scrollTop, snapshot.scrollLeft, snapshot.clientHeight,
      snapshot.visibility.currentAnchorId, snapshot.visibility.visibleMessageIds,
    ];
    if (JSON.stringify(actual) !== JSON.stringify(expected)) {
      throw new Error(name + " mismatch: expected " + JSON.stringify(expected) + ", observed " + JSON.stringify(snapshot));
    }
    phases.push({name, row, snapshot});
  }

  await resize(64, 0);
  await command("end");
  await record("visibility-reading-edge", "m8", [516, 0, 64, "m7", ["m8"]]);
  await resize(64, 1);
  await command("end");
  await record("visibility-reading-gap", "m8", [517, 0, 64, "m7", []]);
  await resize(48, 0);
  await command("end");
  await record("visibility-short-client", "m8", [532, 0, 48, "m7", []]);
  await resize(84, 12);
  await command("start");
  await record("visibility-bottom-edge", "m2", [0, 0, 84, null, ["m1", "m2"]]);

  await resize(240, 12);
  await command("end");
  for (const [direction, sign] of [["ltr", 1], ["rtl", -1]]) {
    await root.evaluate((node, direction) => { node.dir = direction; }, direction);
    const move = margin => sign > 0 ? shift(margin, 0) : shift(0, margin);
    const visible = ["m6", "m7", "m8"];
    await move(498);
    await record("visibility-" + direction + "-edge", "m7", [352, 0, 230, "m3", visible]);
    await move(499);
    await record("visibility-" + direction + "-gap", "m7", [352, 0, 230, "m3", ["m6", "m8"]]);
    await page.mouse.move(190, 130);
    await page.mouse.wheel(sign * 51, 0);
    await record("visibility-" + direction + "-reveal", "m7", [352, sign * 41, 230, "m3", visible]);
  }
  return phases;
}
