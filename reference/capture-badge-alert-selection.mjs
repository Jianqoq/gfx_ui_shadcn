// Measure cross-component pointer selection in the pinned official Badge and Alert.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import "./generate.mjs";

const root = import.meta.dirname;
const port = 4383;
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-badge-alert-selection"),
  optimizeDeps: { entries: ["badge-alert-selection.html"] },
  server: { port, strictPort: true },
});
const gestures = [
  ["badge", "title"], ["title", "badge"], ["title", "description"], ["badge", "description"],
];

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  });
  const page = await browser.newPage({ viewport: { width: 480, height: 240 }, deviceScaleFactor: 1 });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  const reports = [];
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto(`http://127.0.0.1:${port}/badge-alert-selection.html?style=${style}&mode=${mode}`);
    await page.getByTestId("badge").waitFor();
    await page.evaluate(() => document.fonts.ready);
    const positions = {};
    for (const part of ["badge", "title", "description"]) {
      const box = await page.getByTestId(part).boundingBox();
      assert.ok(box);
      positions[part] = [box.x + box.width / 2, box.y + box.height / 2];
    }

    const selected = {};
    for (const [start, end] of gestures) {
      await page.evaluate(() => getSelection().removeAllRanges());
      await page.mouse.move(...positions[start]);
      await page.mouse.down();
      await page.mouse.move(...positions[end], { steps: 16 });
      await page.mouse.up();
      selected[`${start}-${end}`] = await page.evaluate(() => getSelection().toString());
    }
    assert.deepEqual(selected, {
      "badge-title": "fied\nAcc",
      "title-badge": "fied\nAcc",
      "title-description": "ount\nCha",
      "badge-description": "fied\nAccount\nCha",
    });
    reports.push({ style, mode, ...selected });
  }
  assert.deepEqual(errors, []);
  const { commit } = JSON.parse(await fs.readFile(path.resolve(root, "../upstream/manifest.json"), "utf8"));
  await fs.writeFile(path.resolve(root, "../tests/fixtures/badge-alert-selection-browser.json"),
    JSON.stringify({ commit, browser: browser.version(), platform: process.platform, reports }, null, 2) + "\n");
  console.log(`Passed ${reports.length * gestures.length} pinned Badge and Alert drag cases.`);
} finally {
  await browser?.close();
  await server.close();
}
