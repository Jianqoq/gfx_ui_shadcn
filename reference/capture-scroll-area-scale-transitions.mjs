import fs from 'node:fs/promises';
import path from 'node:path';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate-scroll-area.mjs';

const root = import.meta.dirname;
const repo = path.resolve(root, '..');
const server = await createServer({
  root, configFile: path.join(root, 'vite.config.mjs'),
  cacheDir: path.join(repo, 'artifacts/.vite-scroll-area-scale-transitions'),
  configLoader: 'runner', server: { port: 0, watch: null, ws: false },
  optimizeDeps: { entries: ['scroll-area-duplicate.html'], include: ['@base-ui/react/scroll-area'] },
});
const dimensions = { width: 540, height: 320 };
const scales = [1, 1.25, 1.5, 2, 1];
const heldDrag = process.argv.includes('--held-drag');
const kind = heldDrag ? 'dpi-transitions-held' : 'dpi-transitions';
async function settle(page) {
  await page.evaluate(() => new Promise(resolve =>
    requestAnimationFrame(() => requestAnimationFrame(resolve))));
}
async function capture(browser, style, mode, axis) {
  const horizontal = axis === 'horizontal';
  const along = horizontal ? 0 : 1;
  const page = await browser.newPage({ viewport: dimensions, deviceScaleFactor: 1 });
  try {
    const url = new URL('scroll-area-duplicate.html', server.resolvedUrls.local[0]);
    url.search = new URLSearchParams({ style, mode, axis });
    let navigations = 0;
    page.on('framenavigated', frame => { if (frame === page.mainFrame()) navigations++; });
    await page.goto(url.href);
    const firstNavigation = navigations;
    const region = page.getByTestId('area');
    const viewport = region.locator('[data-slot=scroll-area-viewport]');
    const base = horizontal ? page.getByTestId('base') :
      region.locator('[data-slot=scroll-area-scrollbar][data-orientation=vertical]:not([data-testid])');
    const extra = page.getByTestId('extra').locator('[data-slot=scroll-area-thumb]');
    const thumbs = [base.locator('[data-slot=scroll-area-thumb]'), extra];
    await extra.waitFor({ state: 'visible' });
    await page.evaluate(() => document.fonts.ready);
    const session = await page.context().newCDPSession(page);
    await viewport.evaluate(element => { window.originalScrollAreaViewport = element; });
    const read = async () => {
      await settle(page);
      const state = await viewport.evaluate(element => ({
        offset: [element.scrollLeft, element.scrollTop],
        focused: element === document.activeElement,
        retained: element === window.originalScrollAreaViewport,
        scale: devicePixelRatio,
      }));
      const measures = await Promise.all(thumbs.map(thumb => thumb.evaluate((element, horizontal) => {
        const box = element.getBoundingClientRect();
        return horizontal ? [box.width, box.x] : [box.height, box.y];
      }, horizontal)));
      return { ...state, lengths: measures.map(pair => pair[0]), starts: measures.map(pair => pair[1]) };
    };
    const pressThumb = async () => {
      const box = await extra.boundingBox();
      if (!box) throw new Error('Missing additional scrollbar thumb');
      const point = [Math.floor(box.x + box.width / 2), Math.floor(box.y + box.height / 2)];
      await page.mouse.move(...point);
      await page.mouse.down();
      return point;
    };
    const moveAlong = ([x, y], distance) =>
      page.mouse.move(x + (horizontal ? distance : 0), y + (horizontal ? 0 : distance));
    const phases = [];
    for (const scale of scales) {
      await page.getByTestId('reset').click();
      await viewport.focus();
      await page.keyboard.press(horizontal ? 'ArrowRight' : 'ArrowDown');
      const handle = await viewport.elementHandle();
      await page.waitForFunction(([viewport, horizontal]) =>
        viewport[horizontal ? 'scrollLeft' : 'scrollTop'] === 40, [handle, horizontal]);
      await handle.dispose();
      const before = await read();
      if (!before.focused) throw new Error('Keyboard scroll did not retain viewport focus');
      let point;
      let held;
      if (heldDrag) {
        point = await pressThumb();
        await moveAlong(point, 9);
        held = await read();
        if (held.offset[along] <= before.offset[along]) throw new Error('Additional thumb did not start dragging');
      }
      const prior = held ?? before;
      await session.send('Emulation.setDeviceMetricsOverride', { ...dimensions, deviceScaleFactor: scale, mobile: false });
      const retained = await read();
      const {data} = await session.send('Page.captureScreenshot', {format:'png', fromSurface:true});
      const png = Buffer.from(data, 'base64');
      retained.physical = [png.readUInt32BE(16), png.readUInt32BE(20)];
      if (!retained.retained || retained.focused !== prior.focused || retained.scale !== scale ||
          retained.offset[along] !== prior.offset[along] || retained.physical[0] !== dimensions.width * scale ||
          retained.physical[1] !== dimensions.height * scale) {
        throw new Error(JSON.stringify({ style, mode, axis, before, retained }));
      }
      await moveAlong(point ?? await pressThumb(), 18);
      await page.mouse.up();
      const dragged = await read();
      if (navigations !== firstNavigation) throw new Error('Fixture navigated during capture');
      phases.push({ scale, before, ...(held ? { held } : {}), retained, dragged });
    }
    return { style, mode, axis, phases };
  } finally {
    await page.close();
  }
}

async function compareNative(reports) {
  const samePair = (a, b) => a.length === 2 && b.length === 2 && a.every((n, i) => n === b[i]);
  let maximumGeometryDifference = 0;
  for (const {style, mode, axis, phases} of reports) {
    const scene = [style, mode, kind, axis].join('-');
    const filename = path.join(repo, 'artifacts', 'native-scroll-area-' + scene + '.json');
    const actual = JSON.parse(await fs.readFile(filename, 'utf8'));
    if (actual.style !== style || actual.mode !== mode || actual.scene !== kind + '-' + axis ||
        actual.phases.length !== 2 * phases.length) {
      throw new Error(scene + ' has an incomplete native sequence');
    }
    for (const [index, expected] of phases.entries()) {
      const retained = actual.phases[index * 2];
      const dragged = actual.phases[index * 2 + 1];
      if (retained.op !== index + '-retained' || dragged.op !== index + '-dragged' ||
          retained.focused !== expected.retained.focused || !samePair(retained.state.physical, expected.retained.physical) ||
          retained.state.scale !== expected.scale || dragged.state.scale !== expected.scale) {
        throw new Error(scene + ' has different focus or backing metrics at stage ' + index);
      }
      for (const [nativeState, browserState] of [
        [retained.before, expected.before],
        ...(heldDrag ? [[retained.held, expected.held]] : []),
        [retained.state, expected.retained],
        [dragged.state, expected.dragged],
      ]) {
        if (!samePair(nativeState.offset, browserState.offset)) {
          throw new Error(scene + ' has different scroll positions at stage ' + index);
        }
        for (const key of ['starts', 'lengths']) {
          if (nativeState[key].length !== 2 || browserState[key].length !== 2) {
            throw new Error(scene + ' is missing scrollbar geometry at stage ' + index);
          }
          for (const [bar, measurement] of nativeState[key].entries()) {
            const difference = Math.abs(measurement - browserState[key][bar]);
            // Chromium quantizes layout to 1/64 CSS pixels.
            if (!(difference <= 0.025)) {
              throw new Error(scene + ' has different ' + key + ' at stage ' + index);
            }
            maximumGeometryDifference = Math.max(maximumGeometryDifference, difference);
          }
        }
      }
    }
  }
  console.log(reports.length + ' live windows matched; largest geometry difference ' +
    maximumGeometryDifference + ' CSS px');
}

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: true,
  });
  const reports = [];
  for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark'])
    for (const axis of ['vertical', 'horizontal']) {
      const report = await capture(browser, style, mode, axis);
      console.log(style, mode, axis, report.phases.map(({dragged}) => dragged.offset));
      reports.push(report);
    }
  if (process.argv.includes('--compare-native')) await compareNative(reports);
  await fs.mkdir(path.join(repo, 'artifacts'), { recursive: true });
  await fs.writeFile(path.join(repo, (heldDrag ? 'artifacts/scroll-area-scale-transitions-held-browser.json' : 'artifacts/scroll-area-scale-transitions-browser.json')),
    JSON.stringify({ browser: browser.version(), reports }, null, 2) + '\n');
} finally {
  await browser?.close();
  await server.close();
}
