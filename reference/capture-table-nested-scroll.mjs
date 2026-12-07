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
    await page.goto(`http://127.0.0.1:4185/?scene=tables&style=${style}&nestedScroll`, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    const modes = {};
    for (const mode of ["light", "dark"]) {
      const ids = {
        before: `${mode}-keyboard-before`,
        after: `${mode}-keyboard-after`,
        outer: `${mode}-nested-table`,
        inner: `${mode}-nested-body-cell-0-0-inner-table`,
        first: `${mode}-nested-body-cell-0-0-inner-body-cell-0-0-control`,
        last: `${mode}-nested-body-cell-0-0-inner-body-cell-3-1-control`,
        action: `${mode}-nested-body-cell-4-0-control`,
      };
      const trace = {};
      const read = () => page.evaluate(ids => {
        const find = part => document.querySelector(`[data-testid="${ids[part]}"]`);
        const scroll = part => {
          const table = find(part);
          const port = table.parentElement;
          const box = port.getBoundingClientRect();
          return {
            x: box.x, y: box.y,
            client: [port.clientWidth, port.clientHeight],
            offset: [port.scrollLeft, port.scrollTop],
            range: [port.scrollWidth - port.clientWidth, port.scrollHeight - port.clientHeight],
          };
        };
        const focus = Object.keys(ids).find(part => find(part) === document.activeElement) ?? null;
        return {
          outer: scroll("outer"), inner: scroll("inner"), focus,
          expanded: find("last").getAttribute("aria-expanded") === "true",
        };
      }, ids);
      const initial = await read();
      const { x, y } = initial.inner;
      const reset = () => page.evaluate(ids => {
        for (const part of ["outer", "inner"]) {
          document.querySelector(`[data-testid="${ids[part]}"]`).parentElement.scrollTo(0, 0);
        }
      }, ids);
      for (const axis of ["vertical", "horizontal"]) {
        for (const [name, delta] of [["inside", 40], ["cross-inner-edge", 80], ["chain-to-parent", 40]]) {
          await page.mouse.move(x + 24, y + 26);
          await page.mouse.wheel(axis === "horizontal" ? delta : 0, axis === "vertical" ? delta : 0);
          // A separated wheel tick begins a new Chromium scroll sequence at the same point.
          await page.waitForTimeout(700);
          trace[`${axis}-${name}`] = await read();
        }
        await reset();
      }
      await page.getByTestId(ids.before).focus();
      for (const [name, key, focus] of [
        ["tab-first", "Tab", "first"],
        ["tab-last", "Tab", "last"],
        ["activate-last", "Space", "last"],
        ["tab-outer", "Tab", "action"],
        ["tab-after", "Tab", "after"],
        ["backtab-outer", "Shift+Tab", "action"],
        ["backtab-inner", "Shift+Tab", "last"],
        ["arrow-down-at-inner-edge", "ArrowDown", "last"],
        ["arrow-up-in-inner", "ArrowUp", "last"],
      ]) {
        await page.keyboard.press(key);
        if (key.startsWith("Arrow")) await page.waitForTimeout(220);
        trace[name] = await read();
        assert.equal(trace[name].focus, focus, `${style} ${mode} ${name}`);
      }
      modes[mode] = { initial, trace };
    }
    results[style] = modes;
  }
  assert.deepEqual(errors, []);
  await fs.writeFile(path.join(artifacts, "browser-table-nested-scroll.json"), JSON.stringify(results, null, 2) + "\n");
} finally {
  await browser?.close();
  await server.close();
}
