// Capture an authored underline that is drawn only inside the selected text.
import assert from "node:assert/strict";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import { readBadgePixels } from "./badge-capture-pixels.mjs";
import "./generate.mjs";

const root = import.meta.dirname;
const port = 4388;
const server = await createServer({
  root,
  configLoader: "runner",
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.resolve(root, "../artifacts/.vite-badge-authored-selection-underline"),
  optimizeDeps: { entries: ["badge-authored-selection-underline.html"] },
  server: { port, strictPort: true },
});
const offsets = { automatic: 1, "offset-2": 2, "offset-4": 4, existing: 4, overlap: 1 };
const orange = 0xf08c00;

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
  });
  const page = await browser.newPage({ viewport: { width: 300, height: 285 }, deviceScaleFactor: 1 });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    await page.goto(`http://127.0.0.1:${port}/badge-authored-selection-underline.html?style=${style}&mode=${mode}`);
    await page.getByTestId("automatic").waitFor();
    await page.evaluate(() => document.fonts.ready);
    for (const [id, expected] of Object.entries(offsets)) {
      const label = page.getByTestId(id);
      const b = await label.locator("..").boundingBox();
      const clip = { x: Math.floor(b.x), y: Math.floor(b.y), width: Math.ceil(b.width), height: Math.ceil(b.height) };
      const before = await readBadgePixels(page, clip);
      assert(!before.some(row => row.includes(orange)));
      const { left, right, baseline, text } = await label.evaluate(span => {
        const text = span.firstChild;
        const selection = getSelection();
        selection.setBaseAndExtent(text, 4, text, 7);
        const { left, right } = selection.getRangeAt(0).getBoundingClientRect();
        return { left, right, baseline: span.querySelector("[data-baseline]").getBoundingClientRect().top,
          text: selection.toString() };
      });
      assert.equal(text, "MMM");
      const frame = await readBadgePixels(page, clip);
      const ink = [];
      for (const [row, pixels] of frame.entries()) {
        const columns = pixels.flatMap((color, col) => color === orange ? [col + clip.x] : []);
        if (!columns.length) continue;
        assert(columns.length >= 30 && columns.length <= 33, `${style}/${mode}/${id} stroke width`);
        assert(columns[0] >= Math.floor(left) && columns.at(-1) <= Math.ceil(right));
        ink.push(clip.y + row - baseline);
      }
      assert.deepEqual(ink, [expected, expected + 1], `${style}/${mode}/${id} underline rows`);
      if (id === "existing" || id === "overlap") {
        const old = frame[baseline + 1 - clip.y];
        assert(old.filter(color => color === 0x5a1ef0).length >= 70);
        if (id === "existing") {
          assert(old.filter(color => color === 0xdc2850).length >= 30);
        } else {
          assert(old.filter(color => color === orange).length >= 30);
          assert(old.filter(color => color === 0xdc2850).length < 4);
        }
      }
      await page.evaluate(() => getSelection().removeAllRanges());
    }
  }
  assert.deepEqual(errors, []);
  console.log("Passed 20 pinned Badge selection-only underline cases.");
} finally {
  await browser?.close();
  await server.close();
}
