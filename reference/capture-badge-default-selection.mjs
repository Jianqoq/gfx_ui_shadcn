// Measure the default selected background over four authored Badge fills.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import { readBadgePixels } from "./badge-capture-pixels.mjs";
import "./generate.mjs";

const root = import.meta.dirname;
const port = 4387;
const server = await createServer({
  root,
  configLoader: "runner",
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-badge-default-selection"),
  optimizeDeps: { entries: ["badge-default-selection.html"] },
  server: { port, strictPort: true },
});
const colors = { black: 0x00349e, white: 0x3367d1, red: 0x33349e, blue: 0x0034d1 };

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  });
  const page = await browser.newPage({ viewport: { width: 300, height: 190 }, deviceScaleFactor: 1 });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  const reports = [];
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto(`http://127.0.0.1:${port}/badge-default-selection.html?style=${style}&mode=${mode}`);
    await page.getByTestId("black").waitFor();
    await page.evaluate(() => document.fonts.ready);
    assert(await page.evaluate(() => document.hasFocus()));
    const backgrounds = {};
    for (const [id, expected] of Object.entries(colors)) {
      const badge = page.getByTestId(id);
      const text = await badge.evaluate(node => {
        const text = node.firstElementChild.firstChild;
        const selection = getSelection();
        selection.setBaseAndExtent(text, 4, text, 7);
        return selection.toString();
      });
      assert.equal(text, "MMM");
      const { x, y, width, height } = await badge.boundingBox();
      const rows = await readBadgePixels(page, {
        x: Math.floor(x), y: Math.floor(y), width: Math.ceil(width), height: Math.ceil(height),
      });
      const counts = new Map();
      for (const row of rows.slice(3, -3)) {
        for (const color of row.slice(Math.floor(row.length * 0.39), Math.ceil(row.length * 0.61))) {
          counts.set(color, (counts.get(color) ?? 0) + 1);
        }
      }
      const [actual] = [...counts].sort((a, b) => b[1] - a[1])[0];
      assert.equal(actual, expected, `${style}/${mode}/${id} default highlight background`);
      assert([...counts].some(([color, count]) =>
        color >> 16 > 250 && (color >> 8 & 255) > 250 && (color & 255) > 220 && count >= 5),
        `${style}/${mode}/${id} selected foreground`);
      backgrounds[id] = [actual >> 16, actual >> 8 & 255, actual & 255];
    }
    reports.push({ style, mode, backgrounds });
  }
  assert.deepEqual(errors, []);
  const { commit } = JSON.parse(await fs.readFile(path.resolve(root, "../upstream/manifest.json"), "utf8"));
  await fs.writeFile(path.resolve(root, "../tests/fixtures/badge-default-selection-browser.json"),
    JSON.stringify({ commit, browser: browser.version(), platform: process.platform, reports }, null, 2) + "\n");
  console.log(`Passed ${reports.length * Object.keys(colors).length} pinned Badge default selection cases.`);
} finally {
  await browser?.close();
  await server.close();
}
