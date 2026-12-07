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
  const results = {};
  for (const style of ["nova", "vega"]) {
    await page.goto(`http://127.0.0.1:4185/?scene=tables&style=${style}&dualScroll`, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    await page.mouse.move(1000, 1050);
    await page.screenshot({ path: path.join(artifacts, `browser-table-dual-scroll-${style}.png`) });
    const modes = {};
    for (const mode of ["light", "dark"]) {
      const cases = {};
      for (const kind of ["vertical-only", "coupled-gutters", "dual-ltr", "dual-rtl"]) {
        const table = page.getByTestId(`${mode}-${kind}-table`);
        const port = table.locator("..");
        const boxes = await table.evaluate(element => {
          const port = element.parentElement;
          const box = port.getBoundingClientRect();
          const grid = element.getBoundingClientRect();
          return {
            outer: { x: box.x, y: box.y, width: box.width, height: box.height },
            grid: { x: grid.x - box.x, y: grid.y - box.y, width: grid.width, height: grid.height },
            client: [port.clientWidth, port.clientHeight],
            range: [port.scrollWidth - port.clientWidth, port.scrollHeight - port.clientHeight],
            clientLeft: port.clientLeft,
          };
        });
        const trace = {};
        const record = async name => {
          await page.waitForTimeout(220);
          trace[name] = await port.evaluate(element => ({
            offset: [element.scrollLeft, element.scrollTop],
            focused: document.activeElement === element,
          }));
        };
        if (kind.startsWith("dual")) {
          const rtl = kind === "dual-rtl";
          const { x, y, width, height } = boxes.outer;
          const railX = x + (rtl ? 7.5 : width - 7.5);
          await port.focus();
          for (const key of ["ArrowDown", "PageDown", "End", "PageUp", "Home"]) {
            await page.keyboard.press(key);
            await record(key);
          }
          await page.mouse.click(railX, y + height - 22.5);
          await record("arrow-click");
          await page.mouse.click(railX, y + 7.5);
          await record("arrow-reset");
          await page.mouse.move(railX, y + 22);
          await page.mouse.down();
          await page.mouse.move(railX, y + 34, { steps: 9 });
          await page.mouse.up();
          await record("thumb-drag");
          await page.keyboard.press("Home");
          await record("reset-after-drag");
          await page.mouse.move(x + 50, y + 24);
          await page.mouse.wheel(0, 40);
          await record("vertical-wheel");
          await page.mouse.wheel(rtl ? -40 : 40, 0);
          await record("horizontal-wheel");
        }
        cases[kind] = { ...boxes, trace };
      }
      modes[mode] = cases;
    }
    results[style] = modes;
  }
  assert.deepEqual(errors, []);
  await fs.writeFile(path.join(artifacts, "browser-table-dual-scroll.json"), JSON.stringify(results, null, 2) + "\n");
} finally {
  await browser?.close();
  await server.close();
}
