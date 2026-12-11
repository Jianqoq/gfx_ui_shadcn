import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { chromium } from 'playwright-core';
import { createServer } from 'vite';

const root = import.meta.dirname;
const server = await createServer({
  root,
  configFile: path.join(root, 'vite.config.mjs'),
  configLoader: 'native',
  cacheDir: path.join(root, '../artifacts/vite-select-geometry'),
  optimizeDeps: { noDiscovery: true },
});
const cases = [
  { name: 'top-flip', side: 'bottom', x: 240, y: 270, width: 220, scale: 1 },
  { name: 'bottom-flip', side: 'top', x: 240, y: 40, width: 220, scale: 1 },
  { name: 'left-flip', side: 'right', x: 490, y: 140, width: 220, scale: 1 },
  { name: 'right-flip', side: 'left', x: 50, y: 140, width: 220, scale: 1 },
  { name: 'fractional-125', side: 'bottom', x: 120.3125, y: 270, width: 180.125, scale: 1.25 },
  { name: 'fractional-150', side: 'bottom', x: 120.3125, y: 270, width: 180.125, scale: 1.5 },
  { name: 'fractional-200', side: 'bottom', x: 120.3125, y: 270, width: 180.125, scale: 2 },
  { name: 'minimum-width', side: 'bottom', x: 120.3125, y: 270, width: 113.125, scale: 2 },
  { name: 'calculated-top-flip', side: 'bottom', x: 240, y: 270, width: 220, scale: 1, offsets: 'calculated' },
  { name: 'calculated-bottom-flip', side: 'top', x: 240, y: 40, width: 220, scale: 1, offsets: 'calculated' },
  { name: 'calculated-left-flip', side: 'right', x: 490, y: 140, width: 220, scale: 1, offsets: 'calculated' },
  { name: 'calculated-fractional', side: 'bottom', x: 120.3125, y: 270, width: 180.125, scale: 1.25, offsets: 'calculated' },
];
const viewport = { width: 760, height: 360 };
let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe',
  });
  const results = [];
  for (const style of ['nova', 'vega']) {
    for (const spec of cases) {
      const page = await browser.newPage({ viewport, deviceScaleFactor: spec.scale, reducedMotion: 'reduce' });
      const errors = [];
      page.on('pageerror', error => errors.push(error.message));
      const query = new URLSearchParams({ scene: 'selects', style, mode: 'light', case: 'scroll', value: 'option-0', align: 'false', 'position-side': spec.side });
      if (spec.offsets) query.set('position-offsets', spec.offsets);
      await page.goto(`http://127.0.0.1:4185/?${query}`);
      const trigger = page.getByTestId('light-scroll-trigger');
      await trigger.evaluate((element, { x, y, width }) => {
        document.documentElement.style.overflow = 'hidden';
        document.body.style.overflow = 'hidden';
        Object.assign(element.style, { position: 'fixed', left: `${x}px`, top: `${y}px`, width: `${width}px` });
        return document.fonts.ready;
      }, spec);
      await trigger.press('ArrowDown');
      const popup = page.getByTestId('light-scroll-content');
      await popup.waitFor({ state: 'visible' });
      await popup.evaluate(element => Promise.all(element.getAnimations().map(animation => animation.finished.catch(() => {}))));
      const geometry = await popup.evaluate(element => {
        const positioner = element.parentElement;
        const box = element.getBoundingClientRect();
        return {
          side: element.dataset.side,
          x: box.x, y: box.y, width: box.width, height: box.height,
          availableHeight: parseFloat(positioner.style.getPropertyValue('--available-height')),
          deviceAnchorWidth: parseFloat(positioner.style.getPropertyValue('--anchor-width')),
        };
      });
      assert.ok(geometry.height > 0, `${style} ${spec.name} has a visible popup`);
      assert.deepEqual(errors, []);
      results.push({ style, ...spec, geometry });
      await page.close();
    }
  }
  await fs.writeFile(path.join(root, '../tests/fixtures/select-anchor-geometry-browser.json'), `${JSON.stringify(results, null, 2)}\n`);
  for (const { style, name, geometry } of results) console.log(style, name, JSON.stringify(geometry));
} finally {
  await browser?.close();
  await server.close();
}
