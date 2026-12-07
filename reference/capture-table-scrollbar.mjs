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
      modes[mode] = { boxes, trace };
    }
    observed[style] = modes;
  }
  assert.deepEqual(errors, []);
  await fs.writeFile(path.join(artifacts, "browser-table-scrollbar.json"), JSON.stringify(observed, null, 2) + "\n");
} finally {
  await browser?.close();
  await server.close();
}
