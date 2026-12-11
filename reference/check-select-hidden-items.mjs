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

const key = value => ['key', value];
const focus = target => ['focus', target];
const hide = (target, property = 'display') => ['hide', target, property];
const show = (target, property = 'display') => ['show', target, property];
const open = [focus('trigger'), key('ArrowDown')];
const cases = [
  { name: 'arrow-to-hidden', actions: [...open, hide('blueberry'), key('ArrowDown'), key('ArrowDown'), show('blueberry'), key('ArrowDown')] },
  { name: 'focus-hidden-then-restored', actions: [...open, hide('banana'), key('ArrowDown'), show('banana'), focus('content'), key('ArrowDown')] },
  { name: 'open-typeahead-hidden', actions: [...open, hide('cherry'), key('c'), key('ArrowDown')] },
  { name: 'closed-typeahead-hidden', actions: [focus('trigger'), hide('cherry'), key('c'), key('ArrowDown'), key('ArrowDown')] },
  { name: 'visibility-hidden', actions: [...open, hide('blueberry', 'visibility'), key('ArrowDown'), show('blueberry', 'visibility'), key('ArrowDown')] },
  { name: 'focused-visibility-hidden', actions: [...open, hide('banana', 'visibility'), key('ArrowDown'), show('banana', 'visibility'), focus('content'), key('ArrowDown')] },
  { name: 'hidden-group', actions: [...open, hide('group'), show('group'), focus('content'), key('End'), key('Enter')] },
  { name: 'hidden-group-empty-navigation', actions: [...open, hide('group', 'visibility'), key('ArrowDown'), key('End'), show('group', 'visibility'), key('Home'), key('Enter')] },
];
const id = target => `light-selected-${target}`;

let browser;
try {
  await server.listen();
  browser = await chromium.launch({ executablePath: process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe' });
  const results = [];
  for (const style of ['nova', 'vega']) {
    for (const spec of cases) {
      const page = await browser.newPage({ viewport: { width: 760, height: 540 }, reducedMotion: 'reduce' });
      const errors = [];
      page.on('pageerror', error => errors.push(error.message));
      const query = new URLSearchParams({ scene: 'selects', style, mode: 'light', case: 'selected', focus: 'true', align: 'false', modal: 'false' });
      await page.goto(`http://127.0.0.1:4185/?${query}`);
      await page.evaluate(() => document.fonts.ready);
      const steps = [];
      for (const [operation, target, property] of spec.actions) {
        if (operation === 'key') await page.keyboard.press(target);
        else if (operation === 'focus') await page.getByTestId(id(target)).focus();
        else await page.getByTestId(id(target)).evaluate((element, { operation, property }) => {
          element.style[property] = operation === 'show' ? '' : property === 'display' ? 'none' : 'hidden';
        }, { operation, property });
        const state = await page.evaluate(async () => {
          await new Promise(requestAnimationFrame);
          await Promise.allSettled(document.getAnimations().map(animation => animation.finished));
          for (let frame = 0; frame < 3; frame++) await new Promise(requestAnimationFrame);
          const trigger = document.querySelector('[data-testid="light-selected-trigger"]');
          const popup = document.querySelector('[data-testid="light-selected-content"]');
          const log = document.querySelector('[data-testid="light-selected-state"]');
          return {
            open: trigger.getAttribute('aria-expanded') === 'true',
            focus: document.activeElement.dataset.testid ?? null,
            highlighted: popup?.querySelector('[data-highlighted]')?.dataset.testid ?? null,
            value: JSON.parse(log.textContent).value,
            display: document.querySelector('[data-testid="light-selected-value"]').textContent,
          };
        });
        steps.push(state);
      }
      assert.deepEqual(errors, []);
      results.push({ style, ...spec, steps });
      await page.close();
    }
  }
  const lines = results.map(row => `  ${JSON.stringify(row)}`);
  await fs.writeFile(path.join(root, '../tests/fixtures/select-hidden-items-browser.json'), `[\n${lines.join(',\n')}\n]\n`);
  for (const {name, steps} of results.filter(row => row.style === 'nova')) {
    console.log(name, steps.map(({focus, highlighted, value}) => `${focus?.replace('light-selected-','') ?? '-'}:${highlighted?.replace('light-selected-','') ?? '-'}:${value}`).join('  '));
  }
} finally {
  await browser?.close();
  await server.close();
}
