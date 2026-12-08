// Verify focused, blurred and reactivated default selection on actual Badge hosts.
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
const active = { black: 0x00349e, white: 0x3367d1, red: 0x33349e, blue: 0x0034d1 };
const inactive = { black: 0x626262, white: 0xc8c8c8, red: 0xc86262, blue: 0x6262c8 };

async function sample(page, badge, expected, focused, description) {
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
  assert.equal(actual, expected, `${description} background`);
  const foreground = focused ? 255 : 50;
  assert([...counts].some(([color, count]) =>
    [color >> 16, color >> 8 & 255, color & 255].filter(channel => Math.abs(channel - foreground) <= 5).length >= 2
      && count >= 5), `${description} foreground`);
  assert.equal(await page.evaluate(() => getSelection().toString()), "MMM");
  assert.equal(await page.evaluate(() => document.hasFocus()), focused);
  return [actual >> 16, actual >> 8 & 255, actual & 255];
}

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  });
  const context = await browser.newContext({ viewport: { width: 300, height: 190 }, deviceScaleFactor: 1 });
  const page = await context.newPage();
  const other = await context.newPage();
  await other.goto("data:text/html,<title>Inactive selection check</title><p>Second tab</p>");
  const client = await context.newCDPSession(page);
  await client.send("Emulation.setFocusEmulationEnabled", { enabled: false });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  const reports = [];
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.bringToFront();
    await page.goto(`http://127.0.0.1:${port}/badge-default-selection.html?style=${style}&mode=${mode}`);
    await page.getByTestId("black").waitFor();
    await page.evaluate(() => document.fonts.ready);
    const backgrounds = {};
    const inactiveBackgrounds = {};
    for (const [id, expected] of Object.entries(active)) {
      const badge = page.getByTestId(id);
      await badge.evaluate(node => {
        const text = node.firstElementChild.firstChild;
        getSelection().setBaseAndExtent(text, 4, text, 7);
      });
      const description = `${style}/${mode}/${id}`;
      backgrounds[id] = await sample(page, badge, expected, true, `${description} active`);
      await client.send("Emulation.setFocusEmulationEnabled", { enabled: false });
      await other.bringToFront();
      await page.waitForFunction(() => !document.hasFocus(), null, { timeout: 3500 });
      inactiveBackgrounds[id] = await sample(page, badge, inactive[id], false, `${description} inactive`);
      await page.bringToFront();
      await page.waitForFunction(() => document.hasFocus(), null, { timeout: 3500 });
      assert.deepEqual(await sample(page, badge, expected, true, `${description} restored`), backgrounds[id]);
    }
    reports.push({ style, mode, backgrounds, inactiveBackgrounds });
  }
  assert.deepEqual(errors, []);
  const { commit } = JSON.parse(await fs.readFile(path.resolve(root, "../upstream/manifest.json"), "utf8"));
  await fs.writeFile(path.resolve(root, "../tests/fixtures/badge-default-selection-browser.json"),
    JSON.stringify({ commit, browser: browser.version(), platform: process.platform, reports }, null, 2) + "\n");
  console.log(`Passed ${reports.length * Object.keys(active).length * 3} pinned Badge window focus selection cases.`);
} finally {
  await browser?.close();
  await server.close();
}
