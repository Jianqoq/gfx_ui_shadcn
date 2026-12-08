// Record the prepared inline box and its position within the actual fixed Badge.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import "./generate.mjs";

const root = import.meta.dirname;
const port = 4384;
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-badge-inline-leading"),
  optimizeDeps: { entries: ["badge-inline-leading.html"] },
  server: { port, strictPort: true },
});
const cases = ["uniform-pixels", "mixed-pixels", "mixed-unitless"];
const expected = [
  [20, -4, 28, 19, 15],
  [20, -5.5, 31, 22, 16.5],
  [20, -12, 44, 30, 18],
];

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  });
  const page = await browser.newPage({ viewport: { width: 480, height: 260 }, deviceScaleFactor: 1 });
  const failures = [];
  page.on("pageerror", error => failures.push(error.message));
  const reports = [];
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto(`http://127.0.0.1:${port}/badge-inline-leading.html?style=${style}&mode=${mode}`);
    await page.getByTestId("mixed-pixels").waitFor();
    await page.evaluate(() => document.fonts.ready);
    const measurements = [];
    for (const id of cases) {
      const measured = await page.getByTestId(id).evaluate(badge => {
        const outer = badge.getBoundingClientRect();
        const inner = badge.querySelector("[data-line-box]").getBoundingClientRect();
        const baseline = badge.querySelector("[data-baseline]").getBoundingClientRect().top;
        return {
          geometry: [outer.height, inner.top - outer.top, inner.height, baseline - inner.top, baseline - outer.top],
          overflow: getComputedStyle(badge).overflow,
        };
      });
      assert.equal(measured.overflow, "hidden");
      measurements.push({ id, ...measured });
    }
    assert.deepEqual(measurements.map(entry => entry.geometry), expected);
    reports.push({ style, mode, measurements });
  }
  assert.deepEqual(failures, []);
  const { commit } = JSON.parse(await fs.readFile(path.resolve(root, "../upstream/manifest.json"), "utf8"));
  await fs.writeFile(path.resolve(root, "../tests/fixtures/badge-inline-leading-browser.json"),
    JSON.stringify({ commit, browser: browser.version(), platform: process.platform, reports }, null, 2) + "\n");
  console.log(`Passed ${reports.length * cases.length} pinned Badge inline-leading cases.`);
} finally {
  await browser?.close();
  await server.close();
}
