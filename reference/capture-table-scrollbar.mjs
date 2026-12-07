import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const root = import.meta.dirname;
const artifacts = path.join(root, "../artifacts");
const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs") });
let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
    ignoreDefaultArgs: ["--hide-scrollbars"],
  });
  const page = await browser.newPage({ viewport: { width: 1040, height: 1100 }, deviceScaleFactor: 1 });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  const observed = {};
  for (const style of ["nova", "vega"]) {
    await page.goto(`http://127.0.0.1:4185/?scene=tables&style=${style}&keyboard`, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    await page.mouse.move(1000, 1050);
    await page.screenshot({ path: path.join(artifacts, `browser-table-scrollbar-${style}.png`) });
    const modes = {};
    for (const mode of ["light", "dark"]) {
      const byId = name => page.getByTestId(`${mode}-keyboard-${name}`);
      const metrics = async kind => byId(`${kind}-table`).evaluate(table => {
        const port = table.parentElement;
        return {
          clip: port.getBoundingClientRect().toJSON(),
          table: table.getBoundingClientRect().toJSON(),
          gutter: port.offsetHeight - port.clientHeight,
          offset: port.scrollLeft,
          focused: document.activeElement === port,
        };
      });
      const boxes = {};
      for (const kind of ["passive", "rtl", "controls", "fit"]) {
        boxes[kind] = await metrics(kind);
        assert.equal(boxes[kind].gutter, kind === "fit" ? 0 : 15);
      }
      const trace = [];
      const check = async (name, kind, offset) => {
        await page.waitForFunction(([id, x]) =>
          document.querySelector(`[data-testid="${id}"]`).parentElement.scrollLeft === x,
          [`${mode}-keyboard-${kind}-table`, offset]);
        const actual = await metrics(kind);
        assert(actual.focused, `${mode} ${name} changed focus`);
        trace.push({ name, offset: actual.offset });
      };
      await byId("before").focus();
      await page.keyboard.press("Tab");
      await check("passive-tab", "passive", 0);
      const passive = boxes.passive.clip;
      const x = passive.x;
      const y = passive.bottom - 7.5;
      await page.mouse.move(x + 41, y);
      await page.screenshot({ path: path.join(artifacts, `browser-table-scrollbar-${style}-${mode}-hover.png`) });
      await page.mouse.down();
      await page.mouse.move(x + 95, y, { steps: 9 });
      await page.mouse.up();
      await check("thumb-drag", "passive", 158);
      await page.mouse.click(x + 172, y);
      await check("right-button", "passive", 198);
      await page.mouse.click(x + 8, y);
      await check("left-button", "passive", 158);
      await page.mouse.click(x + 30, y);
      await check("track-page", "passive", 1);
      await page.mouse.move(x + 174, y);
      await page.mouse.wheel(40, 0);
      await check("wheel-on-rail", "passive", 41);
      await page.keyboard.press("ArrowRight");
      await check("keyboard-after-pointer", "passive", 81);
      await page.keyboard.press("Tab");
      await check("rtl-tab", "rtl", 0);
      const rtl = boxes.rtl.clip;
      const ry = rtl.bottom - 7.5;
      await page.mouse.move(rtl.x + 138, ry);
      await page.mouse.down();
      await page.mouse.move(rtl.x + 84, ry, { steps: 9 });
      await page.mouse.up();
      await check("rtl-thumb-drag", "rtl", -158);
      await page.mouse.click(rtl.x + 172, ry);
      await check("rtl-right-button", "rtl", -118);
      await page.mouse.move(rtl.x + 8, ry);
      await page.mouse.down();
      await check("rtl-hold-left-edge", "rtl", -240);
      await page.mouse.up();

      const controls = boxes.controls.clip;
      const railY = controls.bottom - 7.5;
      const port = byId("controls-table").locator("..");
      const offset = () => port.evaluate(element => element.scrollLeft);
      const cross = threshold => page.waitForFunction(([id, value]) =>
        document.querySelector(`[data-testid="${id}"]`).parentElement.scrollLeft > value,
        [`${mode}-keyboard-controls-table`, threshold]);
      await page.mouse.move(controls.x + 172, railY);
      await page.mouse.down();
      await cross(0);
      const initial = await offset();
      assert(initial <= 40);
      await cross(90);
      await page.mouse.move(controls.x + 172, railY + 26);
      await page.waitForTimeout(90);
      const paused = await offset();
      assert(paused < 360);
      await page.waitForTimeout(90);
      assert.equal(await offset(), paused);
      await page.mouse.move(controls.x + 172, railY);
      await cross(paused + 50);
      await page.mouse.up();
      await page.waitForTimeout(90);
      const released = await offset();
      await page.waitForTimeout(90);
      assert.equal(await offset(), released);

      await port.evaluate(element => { element.scrollLeft = 0; });
      assert.equal(await offset(), 0);
      await page.mouse.move(controls.x + 132, railY);
      await page.mouse.down();
      await cross(200);
      await page.waitForTimeout(450);
      const track_stop = await offset();
      assert(track_stop >= 380 && track_stop < 445, `held track stopped at ${track_stop}`);
      await page.mouse.up();
      assert.equal(await offset(), track_stop);
      await port.evaluate(element => { element.scrollLeft = 0; });
      await page.waitForTimeout(160);
      await page.mouse.click(controls.x + 172, railY);
      await page.waitForTimeout(35);
      await page.mouse.click(controls.x + 172, railY);
      await page.waitForFunction(id =>
        document.querySelector(`[data-testid="${id}"]`).parentElement.scrollLeft === 80,
        `${mode}-keyboard-controls-table`);
      const double_step = await offset();
      assert((await metrics("rtl")).focused, "holding the scrollbar changed focus");
      modes[mode] = { boxes, trace, hold: { initial, paused, released, track_stop, double_step } };
    }
    observed[style] = modes;
  }
  assert.deepEqual(errors, []);
  await fs.writeFile(path.join(artifacts, "browser-table-scrollbar.json"), JSON.stringify(observed, null, 2) + "\n");
} finally {
  await browser?.close();
  await server.close();
}
