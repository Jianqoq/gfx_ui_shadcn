// Independent settled paint and multi-button oracle against the pinned official component.
import fs from 'node:fs/promises';
import path from 'node:path';
import { createHash } from 'node:crypto';
import './generate-slider.mjs';
import { createServer } from 'vite';
import { chromium } from 'playwright-core';

const root = import.meta.dirname;
const repo = path.resolve(root, '..');
const server = await createServer({ root, configFile: path.join(root, 'vite.config.mjs') });
const cases = JSON.parse(await fs.readFile(path.join(repo, 'tests/fixtures/slider-paint-cases.json'), 'utf8'));
const operations = [
  'initial', 'press', 'away', 'release', 'leave', 'track-down', 'track-away', 'track-up',
  'right-press', 'right-away', 'right-up', 'middle-press', 'middle-away', 'middle-up',
  'mixed-left', 'mixed-right', 'mixed-left-up', 'mixed-right-up', 'post-mixed-away',
  'outside-right', 'outside-left', 'outside-move', 'outside-right-up', 'outside-left-up',
  'captured-left', 'captured-right', 'captured-left-up', 'captured-move', 'captured-right-up',
  'disabled', 'disabled-press', 'disabled-away', 'disabled-up',
];
const presses = {
  press: ['left', 'thumb'], 'track-down': ['left', 'track'],
  'right-press': ['right', 'thumb'], 'middle-press': ['middle', 'thumb'],
  'mixed-left': ['left', 'thumb'], 'mixed-right': ['right', 'thumb'],
  'outside-right': ['right', 'away'], 'outside-left': ['left', 'thumb'],
  'captured-left': ['left', 'thumb'], 'captured-right': ['right', 'away'],
  'disabled-press': ['left', 'thumb'],
};
const releases = {
  release: 'left', 'track-up': 'left', 'right-up': 'right', 'middle-up': 'middle',
  'mixed-left-up': 'left', 'mixed-right-up': 'right',
  'outside-right-up': 'right', 'outside-left-up': 'left',
  'captured-left-up': 'left', 'captured-right-up': 'right', 'disabled-up': 'left',
};
const moves = {
  away: 'away', 'track-away': 'away', 'right-away': 'away', 'middle-away': 'away',
  'post-mixed-away': 'away', 'outside-move': 'away', 'captured-move': 'track',
  'disabled-away': 'away', leave: 'leave',
};
async function settle(page) {
  await page.evaluate(async () => {
    await document.fonts.ready;
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const finite = document.getAnimations().filter(animation => animation.effect?.getTiming().iterations !== Infinity);
    await Promise.allSettled(finite.map(animation => animation.finished));
    await new Promise(resolve => requestAnimationFrame(resolve));
  });
}
async function read(page) {
  return page.evaluate(() => {
    const root = document.querySelector('[data-testid=slider]');
    const control = root.querySelector('[data-slot=slider-track]').parentElement;
    const box = element => {
      const bounds = element.getBoundingClientRect();
      return { x: bounds.x, y: bounds.y, width: bounds.width, height: bounds.height };
    };
    return {
      control: { box: box(control) },
      thumbs: [...root.querySelectorAll('[data-slot=slider-thumb]')].map(thumb => {
        const input = thumb.querySelector('input');
        return { box: box(thumb), now: Number(input.getAttribute('aria-valuenow')),
          focused: input === document.activeElement, hover: thumb.matches(':hover'),
          active: thumb.matches(':active'), shadow: getComputedStyle(thumb).boxShadow };
      }),
    };
  });
}
async function move(page, target) {
  const point = target === 'away' ? { x: 500, y: 350 }
    : target === 'leave' ? { x: 580, y: 380 }
    : await page.evaluate(target => {
      const root = document.querySelector('[data-testid=slider]');
      const thumb = root.querySelector('[data-slot=slider-thumb]').getBoundingClientRect();
      const control = root.querySelector('[data-slot=slider-track]').parentElement.getBoundingClientRect();
      return target === 'track' ? { x: control.x + control.width * .4, y: control.y + control.height * .5 }
        : { x: thumb.x + thumb.width * .5, y: thumb.y + thumb.height * .5 };
    }, target);
  await page.mouse.move(point.x, point.y);
}
async function act(page, operation) {
  if (Object.hasOwn(presses, operation)) {
    const [button, target] = presses[operation];
    await move(page, target);
    await page.mouse.down({ button });
  } else if (Object.hasOwn(releases, operation)) {
    await page.mouse.up({ button: releases[operation] });
  } else if (Object.hasOwn(moves, operation)) {
    await move(page, moves[operation]);
  } else if (operation === 'disabled') {
    await page.evaluate(() => window.setSliderPaintDisabled(true));
  } else if (operation !== 'initial') {
    throw Error(`Unknown pointer operation: ${operation}`);
  }
}
let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true,
  });
  const reports = [];
  for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark']) for (const spec of cases) {
    const page = await browser.newPage({ viewport: { width: 600, height: 400 } });
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.goto(`http://127.0.0.1:4185/slider-paint.html?style=${style}&mode=${mode}&case=${spec.name}`);
    await page.waitForFunction(() => typeof window.setSliderPaintDisabled === 'function');
    await move(page, 'leave');
    const phases = [];
    for (const op of operations) {
      await act(page, op);
      await settle(page);
      const frame = `artifacts/browser-slider-press-${style}-${mode}-${spec.name}-${op}.png`;
      await page.screenshot({ path: path.join(repo, frame) });
      phases.push({ op, frame, state: await read(page) });
    }
    if (errors.length) throw Error(`${spec.name}: ${errors.join('; ')}`);
    reports.push({ style, mode, name: spec.name, phases });
    await page.close();
    console.log(`${style}/${mode}/${spec.name}: captured`);
  }
  const paths = [
    'upstream/base/slider.tsx', 'upstream/styles/nova.css', 'upstream/styles/vega.css',
    'upstream/themes.ts', 'upstream/reference-globals.css', 'upstream/build/base-registry.ts',
    'upstream/build/create-style-map.ts', 'upstream/build/transform-style-map.ts',
    'upstream/build/shadcn-tailwind-4.23.0.css', 'assets/Inter.ttf',
    'tests/fixtures/slider-paint-cases.json', 'reference/slider-paint.html', 'reference/slider-paint.tsx',
    'reference/capture-slider-press.mjs', 'reference/generate-slider.mjs', 'reference/generate.mjs',
    'reference/registry-base.mjs', 'reference/vite.config.mjs', 'reference/package-lock.json', 'reference/cn.ts',
    ...['root/SliderRoot.mjs', 'control/SliderControl.mjs', 'thumb/SliderThumb.mjs',
      'indicator/SliderIndicator.mjs', 'track/SliderTrack.mjs'].map(file => 'reference/node_modules/@base-ui/react/slider/' + file),
  ];
  const sources = Object.fromEntries(await Promise.all(paths.map(async file =>
    [file, createHash('sha256').update(await fs.readFile(path.join(repo, file))).digest('hex')])));
  await fs.writeFile(path.join(repo, 'tests/fixtures/slider-press-browser.json'),
    JSON.stringify({ browser: await browser.version(), sources, reports }, null, 2) + '\n');
  console.log(`${reports.length} official press scenes / ${reports.reduce((count, report) => count + report.phases.length, 0)} states`);
} finally {
  await browser?.close();
  await server.close();
}
