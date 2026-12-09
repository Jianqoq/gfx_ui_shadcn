import fs from 'node:fs/promises';
import path from 'node:path';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate-scroll-area.mjs';

const root = import.meta.dirname;
const repo = path.resolve(root, '..');
const interruptions = process.argv.includes('--interruptions');
const fixtures = JSON.parse(await fs.readFile(path.join(repo, 'tests/fixtures/scroll-area-fling-cases.json'), 'utf8'));
const cases = fixtures.filter(scenario => Boolean(scenario.interrupt) === interruptions);
const raw = process.argv.includes('--without-prediction');
const server = await createServer({
  root, configFile: path.join(root, 'vite.config.mjs'),
  cacheDir: path.join(repo, `artifacts/.vite-scroll-area-fling${raw ? '-raw' : ''}`),
  configLoader: 'runner',
  server: {port: 0, watch: null, ws: false},
  optimizeDeps: {entries: ['scroll-area-focus.html'], include: ['@base-ui/react/scroll-area', '@base-ui/react/direction-provider']},
});

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: true,
    args: raw ? ['--disable-features=ResamplingScrollEvents,ResampleScrollEventsForFling'] : [],
  });
  const reports = [];
  for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark']) {
    const page = await browser.newPage({viewport: {width: 540, height: 320}, hasTouch: true});
    const cdp = await page.context().newCDPSession(page);
    let navigations = 0;
    page.on('framenavigated', frame => {
      if (frame === page.mainFrame()) navigations++;
    });
    for (const scenario of cases) {
      const url = new URL(`scroll-area-focus.html?style=${style}&mode=${mode}&case=${scenario.fixture}`, server.resolvedUrls.local[0]);
      await page.goto(url.href);
      await page.getByTestId('outer').waitFor();
      const navigation = navigations;
      const points = await page.evaluate(async scenario => {
        const viewport = name => document.querySelector(`[data-testid=${name}] > [data-slot=scroll-area-viewport]`);
        const outer = viewport('outer');
        const inner = viewport('inner');
        const sign = scenario.fixture.endsWith('rtl') ? -1 : 1;
        outer.scrollTo(sign * scenario.outer[0], scenario.outer[1]);
        if (scenario.inner) inner.scrollTo(...scenario.inner);
        await document.fonts.ready;
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        const view = inner ?? outer;
        const bounds = view.getBoundingClientRect();
        const offset = node => node ? [node.scrollLeft, node.scrollTop] : null;
        let activations = 0;
        document.querySelector('[data-testid=target]').addEventListener('click', () => activations++);
        const outerBounds = outer.getBoundingClientRect();
        const interrupt = scenario.interrupt && [
          outerBounds.left + scenario.interrupt[0],
          outerBounds.top + scenario.interrupt[1],
        ];
        if (scenario.interruptButton) {
          const button = document.createElement('button');
          button.type = 'button';
          button.textContent = 'Activate';
          button.style.cssText = 'position:absolute;left:310px;top:190px;width:60px;height:30px';
          button.addEventListener('click', () => activations++);
          document.body.append(button);
          if (document.elementFromPoint(...interrupt) !== button) throw new Error('Interruption target missed button');
        }
        const state = () => ({outer: offset(outer), inner: offset(inner), activations});
        const events = [];
        const trail = [];
        for (const type of ['touchstart', 'touchmove', 'touchend']) {
          view.addEventListener(type, event => events.push([type, event.timeStamp, state()]), {passive: true});
        }
        for (const node of [outer, inner].filter(Boolean)) {
          node.addEventListener('scroll', () => trail.push([performance.now(), state()]));
        }
        window.flingCapture = () => ({state: state(), events, trail});
        return {origin: [bounds.x + scenario.origin[0], bounds.y + scenario.origin[1]], interrupt};
      }, scenario);
      const initial = await page.evaluate(() => window.flingCapture().state);
      const start = Date.now();
      for (const [index, [x, y]] of scenario.path.entries()) {
        const timestamp = start + index * scenario.interval;
        if (timestamp > Date.now()) await page.waitForTimeout(timestamp - Date.now());
        await cdp.send('Input.dispatchTouchEvent', {
          type: index === 0 ? 'touchStart' : 'touchMove',
          touchPoints: [{id: 7, x: points.origin[0] + x, y: points.origin[1] + y}],
          timestamp: timestamp / 1000,
        });
      }
      const end = start + (scenario.path.length - 1) * scenario.interval + scenario.release;
      if (end > Date.now()) await page.waitForTimeout(end - Date.now());
      await cdp.send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: [], timestamp: end / 1000});
      let interruption;
      const tap = async ([x, y]) => {
        await cdp.send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{id: 8, x, y}]});
        await page.waitForTimeout(65);
        await cdp.send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
      };
      if (points.interrupt) {
        await page.waitForTimeout(75);
        const before = await page.evaluate(() => window.flingCapture().state);
        await tap(points.interrupt);
        await page.waitForTimeout(50);
        const after = await page.evaluate(() => window.flingCapture().state);
        interruption = {before, after, followup: null};
      }
      await page.waitForTimeout(interruption ? 650 : 2300);
      const {state: settled, events, trail} = await page.evaluate(() => window.flingCapture());
      if (scenario.interruptButton) {
        await tap(points.interrupt);
        await page.waitForTimeout(400);
        interruption.followup = await page.evaluate(() => window.flingCapture().state);
      }
      if (navigations !== navigation) throw new Error(`Scroll Area reloaded during ${style} ${mode} ${scenario.id}`);
      reports.push({style, mode, id: scenario.id, initial, settled, interruption, events, trail});
      console.log(style, mode, scenario.id, settled);
    }
    await page.close();
  }
  await fs.mkdir(path.join(repo, 'artifacts'), {recursive: true});
  const matrix = interruptions ? 'fling-interruptions' : 'fling';
  const output = `artifacts/scroll-area-${matrix}-browser${raw ? '-raw' : ''}.json`;
  await fs.writeFile(path.join(repo, output), JSON.stringify({browser: await browser.version(), reports}, null, 2) + '\n');
} finally {
  await browser?.close();
  await server.close();
}
