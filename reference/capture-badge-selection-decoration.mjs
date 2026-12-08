// Observe the actual stroke entering and leaving the selected glyph range.
import assert from "node:assert/strict";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import "./generate.mjs";

const root = import.meta.dirname;
const port = 4386;
const server = await createServer({
  root,
  configLoader: 'runner',
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-badge-selection-decoration"),
  optimizeDeps: { entries: ["badge-selection-decoration.html"] },
  server: { port, strictPort: true },
});

async function pixels(page, clip) {
  const screenshot = await page.screenshot({ clip });
  return page.evaluate(async source => {
    const image = new Image();
    image.src = source;
    await image.decode();
    const canvas = document.createElement("canvas");
    canvas.width = image.width;
    canvas.height = image.height;
    const ctx = canvas.getContext("2d");
    ctx.drawImage(image, 0, 0);
    const pixels = ctx.getImageData(0, 0, image.width, image.height).data;
    return Array.from({ length: image.height }, (_, row) =>
      Array.from({ length: image.width }, (_, col) => {
        const i = (row * image.width + col) * 4;
        return (pixels[i] << 16) | (pixels[i + 1] << 8) | pixels[i + 2];
      }));
  }, `data:image/png;base64,${screenshot.toString("base64")}`);
}

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  });
  const page = await browser.newPage({ viewport: { width: 300, height: 180 }, deviceScaleFactor: 1 });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto(`http://127.0.0.1:${port}/badge-selection-decoration.html?style=${style}&mode=${mode}`);
    await page.getByTestId("current").waitFor();
    await page.evaluate(() => document.fonts.ready);
    for (const id of ["current", "authored", "transparent"]) {
      const label = page.getByTestId(id);
      const { x, y, width, height } = await label.locator("..").boundingBox();
      const clip = { x: Math.floor(x), y: Math.floor(y), width: Math.ceil(width), height: Math.ceil(height) };
      const before = await pixels(page, clip);
      const bounds = await label.evaluate(span => {
        const text = span.firstChild;
        const selection = getSelection();
        selection.setBaseAndExtent(text, 4, text, 7);
        const { left, right } = selection.getRangeAt(0).getBoundingClientRect();
        return { left, right, text: selection.toString() };
      });
      assert.equal(bounds.text, "MMM");
      const after = await pixels(page, clip);
      const normal = id === "authored" ? 0x5a1ef0 : 0x187149;
      const selected = 0xdc2850;
      const rows = before.flatMap((row, index) =>
        row.filter(pixel => pixel === normal).length >= 90 ? [index] : []);
      assert.deepEqual(rows.length, 2, `${style}/${mode}/${id} stroke rows`);
      for (const row of rows) {
        for (const [a, b] of [
          [bounds.left - 16, bounds.left - 4], [bounds.right + 4, bounds.right + 16],
        ]) {
          assert(after[row].slice(Math.ceil(a) - clip.x, Math.floor(b) - clip.x)
            .every(pixel => pixel === normal), `${style}/${mode}/${id} outside ink`);
        }
        const inside = after[row].slice(Math.ceil(bounds.left) + 3 - clip.x, Math.floor(bounds.right) - 3 - clip.x);
        assert(inside.length >= 20);
        assert(inside.every(pixel => id === "transparent" ? pixel !== normal && pixel !== selected : pixel === selected),
          `${style}/${mode}/${id} selected ink`);
      }
      await page.evaluate(() => getSelection().removeAllRanges());
    }
  }
  assert.deepEqual(errors, []);
  console.log("Passed 12 pinned Badge selection decoration cases.");
} finally {
  await browser?.close();
  await server.close();
}
