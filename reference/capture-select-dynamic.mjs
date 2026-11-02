import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { createServer } from "vite";
import { chromium } from "playwright-core";

const root = import.meta.dirname;
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs") });
let browser;
async function settle(page) {
  for (let frame = 0; frame < 8; frame++) {
    await page.clock.runFor(16);
    await page.evaluate(() => document.body.offsetHeight);
  }
  await page.getByTestId("light-scroll-content").evaluate(element => {
    for (const animation of element.getAnimations({ subtree: true })) animation.finish();
  });
}
async function reading(page, includeRows = false) {
  return page.evaluate(includeRows => {
    const popup = document.querySelector('[data-testid="light-scroll-content"]');
    const list = popup.querySelector('[role="listbox"]');
    const group = document.querySelector('[data-testid="light-scroll-group"]');
    const positioner = popup.parentElement;
    const p = popup.getBoundingClientRect(), g = group.getBoundingClientRect();
    const positionerBox = positioner.getBoundingClientRect();
    const css = getComputedStyle(positioner);
    const scroller = list.clientHeight < list.scrollHeight ? list : popup;
    const arrow = popup.querySelector('[data-slot="select-scroll-down-button"]');
    const a = arrow?.getBoundingClientRect();
    return {
      x: p.x, popupY: p.y, width: p.width, height: p.height,
      groupHeight: g.height, scroll: scroller.scrollTop,
      listHeight: list.clientHeight, listContent: list.scrollHeight,
      maxHeight: parseFloat(getComputedStyle(popup).maxHeight),
      positioner: { y: positionerBox.y, height: positionerBox.height,
        cssHeight: css.height, top: css.top, bottom: css.bottom, maxHeight: css.maxHeight,
        marginTop: css.marginTop, marginBottom: css.marginBottom },
      focused: document.activeElement?.getAttribute("data-testid"),
      down: a ? { x: a.x, y: a.y, width: a.width, height: a.height } : null,
      rows: includeRows ? Array.from(list.querySelectorAll('[role="option"]'), item => ({
        id: item.getAttribute("data-testid"), top: item.offsetTop, height: item.offsetHeight,
      })) : undefined,
    };
  }, includeRows);
}
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  });
  const reports = [];
  for (const style of ["nova", "vega"]) for (const aligned of [false, true]) {
    const page = await browser.newPage({ viewport: { width: 1040, height: 360 }, deviceScaleFactor: 1 });
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.clock.install();
    await page.clock.pauseAt(new Date(Date.now() + 60000));
    await page.goto(`http://127.0.0.1:4185/?scene=selects&case=scroll&mode=light&value=option-0&dynamic=true&style=${style}&align=${aligned}`, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    await page.mouse.move(1000, 350);
    await page.getByTestId("light-scroll-trigger").focus();
    await page.keyboard.press("ArrowDown");
    await settle(page);
    const phases = [];
    for (const op of ["initial", "reheight", "reorder", "replace", "remove", "append"]) {
      if (op !== "initial") {
        await page.evaluate(op => window.dispatchEvent(new CustomEvent("select-fixture-change", { detail: op })), op);
        await settle(page);
      }
      const changed = await reading(page, true);
      const navigation = [];
      for (const key of ["End", "z", "Home"]) {
        if (key === "z") await page.clock.runFor(800);
        await page.keyboard.press(key);
        await settle(page);
        navigation.push(await reading(page));
      }
      const rows = changed.rows;
      assert.equal(navigation[0].focused, rows.at(-1).id);
      assert.equal(navigation[1].focused, "light-scroll-option-1");
      assert.equal(navigation[2].focused, rows[0].id);
      const home = navigation.at(-1);
      const steps = [];
      if (home.down) {
        await page.mouse.move(home.down.x + home.down.width / 2, home.down.y + home.down.height / 2);
        for (let step = 0; step < 3; step++) {
          await page.clock.runFor(40);
          await page.evaluate(() => document.body.offsetHeight);
          steps.push(await reading(page));
        }
        await page.mouse.move(1000, 350);
        await page.clock.runFor(160);
        assert.equal((await reading(page)).scroll, steps.at(-1).scroll);
      }
      phases.push({ op, changed, navigation, steps });
    }
    assert.deepEqual(errors, []);
    await page.screenshot({ path: path.join(root, `../artifacts/browser-select-dynamic-${style}-${aligned}.png`) });
    reports.push({ style, aligned, phases });
    await page.close();
  }
  await fs.writeFile(path.join(root, "../tests/fixtures/select-dynamic-browser.json"), JSON.stringify(reports, null, 2) + "\n");
  console.log(`${reports.length} actual official dynamic sequences; ${reports.reduce((n, r) => n + r.phases.length, 0)} mutation phases`);
} finally {
  await browser?.close();
  await server.close();
}
