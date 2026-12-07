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
  });
  const page = await browser.newPage({ viewport: { width: 1040, height: 1100 }, deviceScaleFactor: 1 });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  const styles = {};
  for (const style of ["nova", "vega"]) {
    await page.goto(`http://127.0.0.1:4185/?scene=tables&style=${style}&keyboard`, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    const modes = {};
    for (const mode of ["light", "dark"]) {
      const id = name => `${mode}-keyboard-${name}`;
      const byId = name => page.getByTestId(id(name));
      for (const kind of ["passive", "rtl", "controls", "fit"]) {
        await byId(`${kind}-table`).evaluate((table, testId) => { table.parentElement.dataset.testid = testId; }, id(`${kind}-viewport`));
      }
      const trace = [];
      const inspect = async (name, focus, kind, expected) => {
        await page.waitForFunction(focusId => document.activeElement?.dataset.testid === focusId, id(focus));
        const viewport = byId(`${kind}-viewport`);
        if (expected !== undefined) {
          await page.waitForFunction(([name, x]) => document.querySelector(`[data-testid="${name}"]`).scrollLeft === x,
            [id(`${kind}-viewport`), expected]);
        }
        const offset = await viewport.evaluate(element => element.scrollLeft);
        trace.push({ name, focus, offset });
        return offset;
      };
      const control = column => `controls-body-cell-0-${column}-control`;
      await byId("before").focus();
      await page.keyboard.press("Tab");
      await inspect("passive-tab", "passive-viewport", "passive", 0);
      assert.equal(await byId("passive-viewport").evaluate(element => getComputedStyle(element).outlineStyle), "auto");
      for (const key of ["ArrowRight", "ArrowRight", "End"]) await page.keyboard.press(key);
      await inspect("passive-right", "passive-viewport", "passive", 80);
      trace.at(-1).clip = await byId("passive-viewport").boundingBox();
      await page.screenshot({ path: path.join(artifacts, `browser-table-keyboard-${style}-${mode}.png`) });
      await byId("passive-viewport").hover();
      await page.mouse.wheel(0, 40);
      await inspect("vertical-wheel", "passive-viewport", "passive", 80);
      await page.keyboard.down("Shift");
      try {
        await page.mouse.wheel(0, 40);
      } finally {
        await page.keyboard.up("Shift");
      }
      await inspect("shift-wheel", "passive-viewport", "passive", 120);
      await page.mouse.move(1000, 1050);
      await page.keyboard.press("Tab");
      await inspect("rtl-tab", "rtl-viewport", "rtl", 0);
      await page.keyboard.press("ArrowLeft");
      await inspect("rtl-left", "rtl-viewport", "rtl", -40);

      await page.keyboard.press("Tab");
      await inspect("first-tab", control(0), "controls", 0);
      await page.keyboard.press("ArrowRight");
      await inspect("inside-right", control(0), "controls", 40);
      await byId("before").focus();
      await byId(control(0)).focus();
      await inspect("partially-visible", control(0), "controls", 40);

      await page.keyboard.press("Tab");
      const mid = await inspect("middle-tab", control(2), "controls");
      const center = await byId(control(2)).evaluate(button => {
        const target = button.getBoundingClientRect();
        const clip = button.closest("[data-slot=table-container]").getBoundingClientRect();
        return (target.left + target.right - clip.left - clip.right) / 2;
      });
      assert(Math.abs(center) <= 0.5 && mid > 40);
      await page.keyboard.press("Shift+Tab");
      await inspect("first-back", control(0), "controls", 0);
      await page.keyboard.press("Tab");
      await inspect("middle-again", control(2), "controls", mid);
      await page.keyboard.press("Tab");
      const end = await byId("controls-viewport").evaluate(element => element.scrollWidth - element.clientWidth);
      await inspect("last-tab", control(4), "controls", end);
      await page.keyboard.press("Space");
      assert.equal(await byId(control(4)).getAttribute("aria-expanded"), "true");
      await page.keyboard.press("Tab");
      await inspect("skip-fitting-viewport", "after", "fit", 0);
      modes[mode] = trace;
    }
    styles[style] = modes;
  }
  assert.deepEqual(errors, []);
  await fs.writeFile(path.join(artifacts, "browser-table-keyboard.json"), JSON.stringify(styles, null, 2) + "\n");
} finally {
  await browser?.close();
  await server.close();
}
