import assert from "node:assert/strict";

const panelSelector = '[data-testid="content"]';
const backdropSelector = '[data-slot="sheet-overlay"]';

function near(actual, expected, tolerance) {
  assert.ok(Math.abs(actual - expected) <= tolerance, `${actual} vs ${expected}`);
}

// Pause and seek the real CSSTransition objects for each property so frame scheduling cannot
// consume part of the deliberately short reversal before its starting sample is read.
async function change(page, next, elapsed) {
  return page.evaluate(async ({next, elapsed, panelSelector, backdropSelector}) => {
    const elements = () => [panelSelector, backdropSelector].map(selector => document.querySelector(selector));
    const previous = elements()[0];
    const old = new Set(elements().flatMap(node => node?.getAnimations() ?? []));
    window.setSheetOpen(next);
    let tracks;
    for (let frame = 0; frame < 14; frame++) {
      await new Promise(requestAnimationFrame);
      tracks = elements().map(node => node?.getAnimations().filter(animation => !old.has(animation)) ?? []);
      if (tracks[0].length === 2 && tracks[1].length === 1) break;
    }
    if (tracks[0].length !== 2 || tracks[1].length !== 1) {
      throw new Error("Sheet did not start its two panel transitions and the backdrop transition");
    }
    for (const animation of tracks.flat()) {
      animation.pause();
      animation.currentTime = elapsed;
    }
    const [panel, backdrop] = elements();
    const {x, y} = panel.getBoundingClientRect();
    return {
      samePanel: previous === panel, x, y,
      panelOpacity: Number(getComputedStyle(panel).opacity),
      backdropOpacity: Number(getComputedStyle(backdrop).opacity),
      durations: Object.fromEntries(tracks.flatMap((group, index) => group.map(animation => [
        (index === 0 ? "panel-" : "backdrop-") + animation.transitionProperty,
        animation.effect.getTiming().duration,
      ]))),
    };
  }, {next, elapsed, panelSelector, backdropSelector});
}

export async function checkSheetReversal(page, origin) {
  let scenes = 0;
  for (const style of ["nova", "vega"]) for (const side of ["top", "right", "bottom", "left"]) {
    await page.goto(`${origin}/?scene=sheets&style=${style}&side=${side}&motion=1`);
    await page.waitForFunction(() => typeof window.setSheetOpen === "function");
    const entry = await change(page, true, 50);
    near(entry.panelOpacity, 0.236587, 0.000002);
    near(entry.backdropOpacity, 0.457252, 0.000002);
    assert.deepEqual(entry.durations, {"panel-opacity":200, "panel-translate":200, "backdrop-opacity":150});

    const exit = await change(page, false, 0);
    assert.ok(exit.samePanel);
    near(exit.x, entry.x, 0.001);
    near(exit.y, entry.y, 0.001);
    near(exit.panelOpacity, entry.panelOpacity, 0.000002);
    near(exit.backdropOpacity, entry.backdropOpacity, 0.000002);
    near(exit.durations["panel-opacity"], 47.31744571374134, 0.001);
    near(exit.durations["panel-translate"], 47.31744571374134, 0.001);
    near(exit.durations["backdrop-opacity"], 68.5877609730496, 0.001);

    const middle = await page.evaluate(selectors => {
      const [panel, backdrop] = selectors.map(selector => document.querySelector(selector));
      for (const node of [panel, backdrop]) for (const animation of node.getAnimations()) animation.currentTime = 19;
      const {x, y} = panel.getBoundingClientRect();
      return {x, y, panelOpacity:Number(getComputedStyle(panel).opacity), backdropOpacity:Number(getComputedStyle(backdrop).opacity)};
    }, [panelSelector, backdropSelector]);
    const reopen = await change(page, true, 0);
    assert.ok(reopen.samePanel);
    near(reopen.x, middle.x, 0.001);
    near(reopen.y, middle.y, 0.001);
    near(reopen.panelOpacity, 0.0906778, 0.000002);
    near(reopen.backdropOpacity, 0.317735, 0.000002);
    near(reopen.durations["panel-opacity"], 181.86444034465646, 0.001);
    near(reopen.durations["panel-translate"], 181.86444034465646, 0.001);
    near(reopen.durations["backdrop-opacity"], 102.3397922036005, 0.001);
    scenes++;
  }

  await page.reload();
  await page.waitForFunction(() => typeof window.setSheetOpen === "function");
  await change(page, true, 50);
  await change(page, false, 0);
  // Completing the panel while its backdrop is paused still removes both nodes.
  await page.locator(panelSelector).evaluate(panel => panel.getAnimations().forEach(animation => animation.finish()));
  await page.locator(panelSelector).waitFor({state:"detached"});
  assert.equal(await page.locator(backdropSelector).count(), 0);
  assert.deepEqual(await page.evaluate(() => window.sheetComplete), [false]);
  console.log(`Official Sheet: ${scenes} retained panel/backdrop reversal profiles and exit completion passed`);
}
