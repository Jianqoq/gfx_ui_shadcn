import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const root = import.meta.dirname;
const artifacts = path.join(root, "../artifacts");
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  optimizeDeps: { entries: ["index.html"] },
});
let browser;
try {
  await fs.mkdir(artifacts, { recursive: true });
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  });
  const errors = [];
  for (const dpi of [100, 125, 150, 200]) {
    const page = await browser.newPage({
      viewport: { width: 1040, height: 1000 },
      deviceScaleFactor: dpi / 100,
    });
    page.on("pageerror", error => errors.push(error.message));
    for (const style of ["nova", "vega"]) {
      for (const group of ["composition", "media", "raster"]) {
        await page.goto(`http://127.0.0.1:4185/?scene=cards&style=${style}&group=${group}`, { waitUntil: "networkidle" });
        await page.evaluate(() => document.fonts.ready);
        await page.locator("img").evaluateAll(images => Promise.all(images.map(image => image.decode())));
        assert.equal(await page.evaluate(() => devicePixelRatio), dpi / 100);
        const rows = await page.locator("[data-testid]").evaluateAll(nodes => nodes.map(node => {
          const { x, y, width, height } = node.getBoundingClientRect();
          return { id: node.dataset.testid, slot: node.dataset.slot, box: { x, y, width, height } };
        }));
        const stem = path.join(artifacts, `browser-card-scale-${style}-${group}-${dpi}`);
        await page.screenshot({ path: stem + ".png" });
        await fs.writeFile(stem + ".json", JSON.stringify(rows, null, 2) + "\n");
      }
    }
    await page.close();
  }
  assert.deepEqual(errors, []);
} finally {
  await browser?.close();
  await server.close();
}
