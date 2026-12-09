import fs from 'node:fs/promises';
import path from 'node:path';
import {spawn} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {createInterface} from 'node:readline';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate-scroll-area.mjs';

const root = import.meta.dirname;
const repo = path.resolve(root, '..');
const interruptions = process.argv.includes('--interruptions');
const mixedWheel = process.argv.includes('--mixed-wheel');
const sequenceFling = process.argv.includes('--sequence-fling');
const sequence = sequenceFling || process.argv.includes('--sequence');
const fixturePath = `scroll-area-${sequenceFling ? 'sequence-fling' : sequence ? 'sequence' : mixedWheel ? 'wheel' : 'fling'}-cases.json`;
const fixtures = JSON.parse(await fs.readFile(path.join(repo, 'tests/fixtures', fixturePath), 'utf8'));
const cases = fixtures.filter(scenario => Boolean(scenario.interrupt) === interruptions);
const raw = process.argv.includes('--without-prediction');
const executablePath = process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe';

async function captureContactFrames(page, origin, {frames, interval, release}) {
  const read = () => page.evaluate(() => window.flingCapture().state);
  // CDP touch emulation can split a complete frame and miss a second finger's slop.
  // Drive both native windows through the same injection helper for this matrix.
  const title = 'Scroll Area fixture ' + randomUUID();
  await page.evaluate(value => { document.title = value; }, title);
  await page.bringToFront();
  const child = spawn('pwsh', [
    '-NoProfile', '-NonInteractive', '-File', path.join(repo, 'tools/capture_browser_touch_frames.ps1'),
    '-Title', title, '-ProcessName', path.parse(executablePath).name,
  ], {windowsHide: true, stdio: ['pipe', 'pipe', 'pipe'], timeout: 20000});
  let errors = '';
  child.stderr.setEncoding('utf8').on('data', data => { errors += data; });
  const exited = new Promise(resolve => {
    child.once('error', resolve);
    child.once('close', resolve);
  });
  child.stdin.on('error', () => {});
  child.stdin.write(JSON.stringify({origin, frames, interval, release}) + '\n');
  const reports = [];
  try {
    for await (const line of createInterface({input: child.stdout})) {
      if (line !== 'sample') throw new Error(line);
      reports.push(await read());
      child.stdin.write('next\n');
    }
  } finally {
    child.stdin.end();
  }
  const result = await exited;
  if (result instanceof Error) throw result;
  if (result !== 0) throw new Error(errors || 'Browser touch injection did not complete');
  if (reports.length !== (interval ? 0 : frames.length)) {
    throw new Error('Incomplete browser touch samples');
  }
  await page.waitForTimeout(interval ? 2300 : 300);
  const settled = await read();
  return interval ? {settled} : {frames: reports, settled};
}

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
    executablePath,
    headless: !sequence,
    args: [
      ...(raw ? ['--disable-features=ResamplingScrollEvents,ResampleScrollEventsForFling'] : []),
      ...(sequence ? ['--touch-events=enabled', '--force-renderer-accessibility'] : []),
    ],
  });
  const reports = [];
  for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark']) {
    let page;
    let cdp;
    let navigations = 0;
    for (const scenario of cases) {
      // A native touch sequence can leave input state on the current browser widget
      // after navigation. Give each scenario its own context, as the native fixture does.
      if (sequence || !page) {
        await page?.close();
        page = await browser.newPage({viewport: {width: 540, height: 320}, hasTouch: !sequence});
        cdp = sequence ? null : await page.context().newCDPSession(page);
        navigations = 0;
        page.on('framenavigated', frame => {
          if (frame === page.mainFrame()) navigations++;
        });
      }
      const url = new URL(`scroll-area-focus.html?style=${style}&mode=${mode}&case=${scenario.fixture}`, server.resolvedUrls.local[0]);
      await page.goto(url.href);
      await page.getByTestId('outer').waitFor();
      const navigation = navigations;
      const points = await page.evaluate(async scenario => {
        const viewport = name => document.querySelector(`[data-testid=${name}] > [data-slot=scroll-area-viewport]`);
        const outer = viewport('outer');
        const inner = viewport('inner');
        let peer;
        if (scenario.peer) {
          peer = document.createElement('div');
          peer.style.cssText = 'position:absolute;left:310px;top:30px;width:150px;height:140px;overflow:auto';
          const body = document.createElement('div');
          body.style.cssText = 'width:230px;height:500px';
          peer.append(body);
          document.body.append(peer);
          peer.scrollTo(...scenario.peer);
        }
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
        let wheelEvents = 0;
        if (scenario.wheel) {
          document.addEventListener('wheel', () => wheelEvents++, {capture: true, passive: true});
        }
        const state = () => ({
          outer: offset(outer), inner: offset(inner),
          ...(scenario.wheel ? {peer: offset(peer), wheelEvents} : {activations}),
        });
        const wheelPoint = () => {
          const {part} = scenario.wheel;
          const target = part === 'peer' ? peer : part === 'viewport' ? outer
            : outer.parentElement.querySelector(`[data-slot=scroll-area-scrollbar][data-orientation=${part}]`);
          const r = target.getBoundingClientRect();
          const point = [r.x + r.width / 2, r.y + r.height / 2];
          if (!target.contains(document.elementFromPoint(...point))) throw new Error(`Wheel missed the ${part}`);
          return point;
        };
        const events = [];
        const trail = [];
        for (const type of ['touchstart', 'touchmove', 'touchend']) {
          view.addEventListener(type, event => events.push([type, event.timeStamp, state()]), {passive: true});
        }
        for (const node of [outer, inner].filter(Boolean)) {
          node.addEventListener('scroll', () => trail.push([performance.now(), state()]));
        }
        window.flingCapture = () => ({state: state(), events, trail, wheelPoint});
        return {origin: [bounds.x + scenario.origin[0], bounds.y + scenario.origin[1]], interrupt};
      }, scenario);
      const initial = await page.evaluate(() => window.flingCapture().state);
      if (sequence) {
        const result = await captureContactFrames(page, points.origin, scenario);
        if (navigations !== navigation) throw new Error(`Scroll Area reloaded during ${style} ${mode} ${scenario.id}`);
        reports.push({style, mode, id: scenario.id, initial, ...result});
        console.log(style, mode, scenario.id, result.settled);
        continue;
      }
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
      let wheel;
      const injectWheel = async () => {
        await page.waitForTimeout(scenario.wheel.after);
        const {state: before, point: [x, y]} = await page.evaluate(() => {
          const {state, wheelPoint} = window.flingCapture();
          return {state, point: wheelPoint()};
        });
        const [deltaX, deltaY] = scenario.wheel.delta;
        await cdp.send('Input.dispatchMouseEvent', {type: 'mouseWheel', x, y, deltaX, deltaY});
        await page.waitForTimeout(50);
        wheel = {before, after: await page.evaluate(() => window.flingCapture().state)};
      };
      if (scenario.wheel?.duringContact) await injectWheel();
      if (end > Date.now()) await page.waitForTimeout(end - Date.now());
      await cdp.send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: [], timestamp: end / 1000});
      if (scenario.wheel && !scenario.wheel.duringContact) await injectWheel();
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
      await page.waitForTimeout(interruption || mixedWheel ? 650 : 2300);
      const {state: settled, events, trail} = await page.evaluate(() => window.flingCapture());
      if (scenario.interruptButton) {
        await tap(points.interrupt);
        await page.waitForTimeout(400);
        interruption.followup = await page.evaluate(() => window.flingCapture().state);
      }
      if (navigations !== navigation) throw new Error(`Scroll Area reloaded during ${style} ${mode} ${scenario.id}`);
      reports.push({style, mode, id: scenario.id, initial, settled, interruption, wheel, events, trail});
      console.log(style, mode, scenario.id, settled);
    }
    await page?.close();
  }
  await fs.mkdir(path.join(repo, 'artifacts'), {recursive: true});
  const matrix = sequenceFling ? 'sequence-fling' : sequence ? 'sequence' : mixedWheel ? 'mixed-wheel' : interruptions ? 'fling-interruptions' : 'fling';
  const output = `artifacts/scroll-area-${matrix}-browser${raw ? '-raw' : ''}.json`;
  await fs.writeFile(path.join(repo, output), JSON.stringify({browser: await browser.version(), reports}, null, 2) + '\n');
} finally {
  await browser?.close();
  await server.close();
}
