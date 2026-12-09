import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate-scroll-area.mjs';

const root = import.meta.dirname;
const repo = path.resolve(root, '..');
const fixturePath = 'tests/fixtures/scroll-area-keyboard-wheel-cases.json';
const cases = JSON.parse(await fs.readFile(path.join(repo, fixturePath)));
const focusCases = JSON.parse(await fs.readFile(path.join(repo, 'tests/fixtures/scroll-area-focus-cases.json')));
const server = await createServer({
  root, configFile: path.join(root, 'vite.config.mjs'),
  cacheDir: path.join(repo, 'artifacts/.vite-scroll-area-keyboard-wheel'),
  server: {watch: null, ws: false},
  optimizeDeps: {entries: ['scroll-area-focus.html'], include: ['@base-ui/react/scroll-area', '@base-ui/react/direction-provider']},
});

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: true,
  });
  const reports = [];
  for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark']) {
    const page = await browser.newPage({viewport: {width: 540, height: 320}});
    for (const scenario of cases) {
      const fixture = scenario.fixture ?? 'covers-viewport';
      const {rtl} = focusCases.find(row => row.name === fixture);
      const url = new URL('scroll-area-focus.html', server.resolvedUrls.local[0]);
      url.search = new URLSearchParams({style, mode, case: fixture});
      await page.goto(url.href);
      const outer = page.getByTestId('outer').locator(':scope > [data-slot=scroll-area-viewport]');
      const inner = page.getByTestId('inner').locator(':scope > [data-slot=scroll-area-viewport]');
      const focused = scenario.focus === 'inner' ? inner : outer;
      await focused.evaluate(view => view.focus({preventScroll: true}));
      await page.mouse.move(500, 300);
      await outer.evaluate(async (view, {scenario, rtl}) => {
        const inner = view.querySelector('[data-testid=inner] > [data-slot=scroll-area-viewport]');
        const focus = scenario.focus === 'inner' ? inner : view;
        const read = element => [element.scrollLeft, element.scrollTop];
        const offsets = () => [read(view), ...(inner ? [read(inner)] : [])];
        const scrollers = inner ? [view, inner] : [view];
        const activity = () => scrollers.map(element => ['horizontal', 'vertical'].map(axis => {
          const root = element.parentElement;
          const rails = [...root.querySelectorAll('[data-slot=scroll-area-scrollbar][data-orientation="' + axis + '"]')];
          const rail = rails.find(rail => rail.closest('[data-slot=scroll-area]') === root);
          if (!rail) throw new Error('Missing ' + axis + ' rail for ' + root.dataset.testid);
          return rail.hasAttribute('data-scrolling');
        }));
        activity();
        const sign = rtl ? -1 : 1;
        const [x, y] = scenario.outer ?? [50, 100];
        view.scrollTo(sign * x, y);
        if (inner) inner.scrollTo(sign * scenario.inner[0], scenario.inner[1]);
        await document.fonts.ready;
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        window.mixedCapture = new Promise(resolve => {
          const doc = view.ownerDocument;
          doc.addEventListener('keydown', () => {
            const begin = performance.now();
            const elapsed = () => Math.round(performance.now() - begin);
            const samples = [[0, offsets()]];
            const scrollEvents = [];
            let wheel = null;
            function onScroll(event) {
              if (event.target === view || event.target === inner) scrollEvents.push([elapsed(), offsets()]);
            }
            doc.addEventListener('scroll', onScroll, true);
            doc.addEventListener('wheel', event => {
              const target = event.target;
              const rail = target.closest('[data-slot=scroll-area-scrollbar]');
              wheel = {
                time: elapsed(), offsets: offsets(), delta: [event.deltaX, event.deltaY],
                target: rail ? 'rail' : target.closest('[data-testid=inner]') ? 'inner' : 'outer',
              };
            }, {capture: true, once: true, passive: true});
            function frame() {
              const time = elapsed();
              const point = offsets();
              if (point.some(([x,y], i) => x !== samples.at(-1)[1][i][0] || y !== samples.at(-1)[1][i][1])) {
                samples.push([time, point]);
              }
              if (time < 370) requestAnimationFrame(frame);
              else {
                doc.removeEventListener('scroll', onScroll, true);
                resolve({
                  initial: samples[0][1], settled: point, wheel, samples, activity: activity(),
                  wheelScrollEvents: scrollEvents.filter(([clock]) => Math.abs(clock - wheel?.time) <= 20),
                  focusHeld: doc.activeElement === focus,
                });
              }
            }
            requestAnimationFrame(frame);
          }, {capture: true, once: true});
        });
      }, {scenario, rtl});
      await page.mouse.move(...scenario.point);
      await page.keyboard.press(scenario.key ?? 'ArrowDown');
      await page.waitForTimeout(scenario.delay ?? 55);
      await page.mouse.wheel(...scenario.wheel);
      const receipt = await page.evaluate(() => window.mixedCapture);
      const target = scenario.target ?? 'outer';
      if (!receipt.focusHeld || receipt.wheel?.target !== target ||
          receipt.wheel.delta.some((delta, i) => delta !== scenario.wheel[i])) {
        throw new Error(JSON.stringify({style, mode, scenario, wheel: receipt.wheel, focusHeld: receipt.focusHeld}));
      }
      const frame = ['artifacts/browser-scroll-area', style, mode, 'keyboard-wheel', scenario.id].join('-') + '.png';
      await page.screenshot({path: path.join(repo, frame)});
      reports.push({style, mode, operation: scenario.id, frame, ...receipt});
      console.log(style, mode, scenario.id, JSON.stringify(receipt.settled), receipt.wheel.time);
    }
    await page.close();
  }
  const focusFixture = JSON.parse(await fs.readFile(path.join(repo, 'tests/fixtures/scroll-area-focus-browser.json')));
  const paths = [...Object.keys(focusFixture.sources), fixturePath, 'reference/capture-scroll-area-keyboard-wheel.mjs'];
  const sources = Object.fromEntries(await Promise.all(paths.map(async file => [
    file, createHash('sha256').update(await fs.readFile(path.join(repo, file))).digest('hex'),
  ])));
  const output = {browser: await browser.version(), sources, reports};
  await fs.writeFile(path.join(repo, 'tests/fixtures/scroll-area-keyboard-wheel-browser.json'), JSON.stringify(output, null, 2) + '\n');
} finally {
  await browser?.close();
  await server.close();
}
