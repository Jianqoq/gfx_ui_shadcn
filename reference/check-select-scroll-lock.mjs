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
const viewport = { width: 760, height: 540 };
const steps = JSON.parse(await fs.readFile(path.join(root, '../tests/fixtures/select-wheel.json'), 'utf8'));
const cases = [
  { name: 'normal-nonmodal', align: false, modal: false, locked: false },
  { name: 'aligned-nonmodal', align: true, modal: false, locked: true },
  { name: 'fallback-nonmodal', align: true, modal: false, locked: false, top: 8 },
  { name: 'normal-modal', align: false, modal: true, locked: true },
  { name: 'touch-narrow-modal', align: true, modal: true, touch: true, locked: false },
  { name: 'touch-trigger-width-only', align: true, modal: true, touch: true, width: 740, locked: false },
  { name: 'touch-20-gutter', align: true, modal: true, touch: true, width: 740, popupMinWidth: 740, locked: true, resize: 800 },
  { name: 'touch-21-gutter', align: true, modal: true, touch: true, width: 739, popupMinWidth: 739, locked: false, resize: 759 },
  { name: 'touch-wide-nonmodal', align: true, modal: false, touch: true, width: 740, popupMinWidth: 740, locked: false },
];

async function readLock(page) {
  return page.evaluate(async () => {
    // ScrollLocker applies and releases document styles in zero-delay tasks.
    for (let frame = 0; frame < 4; frame++) await new Promise(requestAnimationFrame);
    return [document.documentElement, document.body].some(element => element.style.overflowY === 'hidden');
  });
}

async function wheelDocument(page) {
  await page.mouse.move(viewport.width - 20, viewport.height - 30);
  const before = await page.evaluate(() => window.scrollY);
  await page.mouse.wheel(0, 100);
  const after = await page.evaluate(async () => {
    for (let frame = 0; frame < 5; frame++) await new Promise(requestAnimationFrame);
    return window.scrollY;
  });
  return after > before;
}

async function wheelList(page, popup, spec) {
  const box = await popup.boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  const read = () => popup.evaluate(async element => {
    for (let frame = 0; frame < 6; frame++) await new Promise(requestAnimationFrame);
    const group = element.querySelector('[data-testid$="-scroll-group"]');
    const y = element.getBoundingClientRect().top - group.getBoundingClientRect().top;
    return [y, element.offsetHeight, window.scrollX, window.scrollY];
  });
  const [top, height, ...origin] = await read();
  assert.deepEqual(origin, [0, 48], spec.name);
  for (const step of steps) {
    if (step.shift) await page.keyboard.down('Shift');
    await page.mouse.wheel(...step.delta);
    const actual = await read();
    if (step.shift) await page.keyboard.up('Shift');
    assert.deepEqual(actual, [top + step.list, height, ...(spec.locked ? origin : step.page)],
      `${spec.name} ${step.name} wheel`);
  }
}

let browser;
try {
  await server.listen();
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe' });
  const evidence = [];
  for (const style of ['nova', 'vega']) {
    for (const {spec, mode} of cases.flatMap(spec =>
      (spec.touch ? ['light'] : ['light', 'dark']).map(mode => ({spec, mode})))) {
      const page = await browser.newPage({ viewport, hasTouch: spec.touch === true, reducedMotion: 'reduce' });
      const query = new URLSearchParams({ scene: 'selects', style, mode, case: 'scroll', value: 'option-0', align: spec.align, modal: spec.modal });
      if (spec.popupMinWidth) query.set('popup-min-width', String(spec.popupMinWidth));
      await page.goto(`http://127.0.0.1:4185/?${query}`);
      const trigger = page.getByTestId(`${mode}-scroll-trigger`);
      await trigger.evaluate((element, {top, width, touch}) => {
        document.querySelector('main').style.width = touch ? '100%' : '1040px';
        Object.assign(element.style, { position: 'fixed', left: `${width ? 5 : 100}px`, top: `${top ?? 140}px`, width: `${width ?? 220}px` });
        return document.fonts.ready;
      }, spec);
      assert.equal(await readLock(page), false);
      if (!spec.touch) assert.equal(await wheelDocument(page), true, `${style} ${spec.name} closed wheel`);
      await page.evaluate(touch => window.scrollTo(0, touch ? 0 : 48), spec.touch === true);
      if (spec.touch) await trigger.tap();
      else await trigger.press('ArrowDown');
      const popup = page.getByTestId(`${mode}-scroll-content`);
      await popup.waitFor({ state: 'visible' });
      const locked = await readLock(page);
      const side = await popup.getAttribute('data-side');
      assert.equal(locked, spec.locked, `${style} ${spec.name}: side ${side}`);
      if (!spec.touch) {
        await wheelList(page, popup, spec);
        assert.equal(await wheelDocument(page), !locked, `${style} ${spec.name} open wheel`);
      }
      if (spec.resize) {
        await page.setViewportSize({ width: spec.resize, height: viewport.height });
        assert.equal(await readLock(page), locked, `${style} ${spec.name} resize retains the touch decision`);
        assert.equal(await popup.isVisible(), true, `${style} ${spec.name} resize keeps ordinary anchoring open`);
      }
      await page.keyboard.press('Escape');
      await popup.waitFor({ state: 'hidden' });
      assert.equal(await readLock(page), false, `${style} ${spec.name} release`);
      if (!spec.touch) assert.equal(await wheelDocument(page), true, `${style} ${spec.name} wheel after close`);
      if (mode === 'light') evidence.push({ style, ...spec, side });
      else assert.equal(side, evidence.at(-1).side);
      await page.close();
    }
  }
  await fs.writeFile(path.join(root, '../tests/fixtures/select-scroll-lock-browser.json'), `${JSON.stringify(evidence, null, 2)}\n`);
  console.log(`${evidence.length} official Select lock cases, including ${evidence.filter(c => !c.touch).length * 2 * steps.length} light/dark wheel checks`);
} finally {
  await browser?.close();
  await server.close();
}
