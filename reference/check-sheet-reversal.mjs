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
      translate: getComputedStyle(panel).translate,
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


export async function checkSheetSideChanges(page, origin) {
  let scenes = 0;
  for (const style of ["nova", "vega"]) for (const width of [960, 480]) for (const [from, to] of [
    ["right", "top"], ["top", "left"], ["left", "bottom"], ["bottom", "right"],
  ]) for (const exiting of [false, true]) {
    await page.setViewportSize({width, height:720});
    await page.goto(`${origin}/?scene=sheets&style=${style}&side=${from}&motion=1`);
    await page.waitForFunction(() => typeof window.setSheetSide === "function");
    let before = await change(page, true, 50);
    if (exiting) {
      await page.evaluate(selectors => {
        for (const selector of selectors) {
          for (const animation of document.querySelector(selector).getAnimations()) animation.finish();
        }
      }, [panelSelector, backdropSelector]);
      await page.waitForFunction(() => window.sheetComplete?.includes(true));
      before = await change(page, false, 50);
    }
    const after = await page.evaluate(async ({to, exiting, panelSelector, backdropSelector}) => {
      const panel = document.querySelector(panelSelector);
      const backdrop = document.querySelector(backdropSelector);
      const original = panel.getAnimations();
      const originalBackdrop = backdrop.getAnimations()[0];
      const nextFrame = () => new Promise(requestAnimationFrame);
      window.setSheetSide(to);
      let changed = [];
      for (let frame = 0; frame < (exiting ? 14 : 2); frame++) {
        await nextFrame();
        changed = panel.getAnimations().filter(animation => !original.includes(animation));
        if (changed.length) break;
      }
      for (const animation of changed) {
        animation.pause();
        animation.currentTime = 0;
      }
      const {x, y, width, height} = panel.getBoundingClientRect();
      const css = getComputedStyle(panel);
      return {
        samePanel: panel === document.querySelector(panelSelector),
        sameOpacity: panel.getAnimations().find(animation => animation.transitionProperty === "opacity")
          === original.find(animation => animation.transitionProperty === "opacity"),
        sameBackdrop: backdrop.getAnimations()[0] === originalBackdrop,
        changed: changed.map(animation => animation.transitionProperty),
        duration: changed[0]?.effect.getTiming().duration,
        translate: css.translate,
        panelOpacity: Number(css.opacity),
        backdropOpacity: Number(getComputedStyle(backdrop).opacity),
        x, y, width, height,
      };
    }, {to, exiting, panelSelector, backdropSelector});
    assert.ok(after.samePanel && after.sameOpacity && after.sameBackdrop);
    assert.deepEqual(after.changed, exiting ? ["translate"] : []);
    assert.equal(after.duration, exiting ? 200 : undefined);
    const [dx = 0, dy = 0] = before.translate.split(" ").map(value => Number.parseFloat(value));
    const [x = 0, y = 0] = after.translate.split(" ").map(value => Number.parseFloat(value));
    near(x, dx, 0.001);
    near(y, dy, 0.001);
    near(after.x, (to === "right" ? width - after.width : 0) + dx, 0.001);
    near(after.y, (to === "bottom" ? 720 - after.height : 0) + dy, 0.001);
    near(after.panelOpacity, before.panelOpacity, 0.000002);
    near(after.backdropOpacity, before.backdropOpacity, 0.000002);

    if (exiting) {
      await page.locator(panelSelector).evaluate(async panel => {
        panel.getAnimations().find(animation => animation.transitionProperty === "opacity").finish();
        for (let frame = 0; frame < 3; frame++) await new Promise(requestAnimationFrame);
      });
      assert.equal(await page.locator(panelSelector).count(), 1);
      assert.deepEqual(await page.evaluate(() => window.sheetComplete), [true]);
      await page.locator(panelSelector).evaluate(panel => {
        panel.getAnimations().find(animation => animation.transitionProperty === "translate").finish();
      });
      await page.locator(panelSelector).waitFor({state:"detached"});
      assert.equal(await page.locator(backdropSelector).count(), 0);
      assert.deepEqual(await page.evaluate(() => window.sheetComplete), [true, false]);
    }
    scenes++;
  }
  console.log(`Official Sheet: ${scenes} live edge changes preserve paint and panel completion`);
}
