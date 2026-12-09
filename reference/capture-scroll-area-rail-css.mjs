import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {chromium} from 'playwright-core';
import {createDirectionServer} from './capture-scroll-area-direction.mjs';

const repo = path.resolve(import.meta.dirname, '..');
const artifacts = path.join(repo, 'artifacts');
const phases = ['initial', 'move', 'rail-flip', 'track', 'drag', 'rail-reset', 'move-reset'];
const other = direction => direction === 'ltr' ? 'rtl' : 'ltr';
const server = await createDirectionServer();
let browser;

async function refresh(page) {
  // Use the real Base UI scroll listener to sample authored CSS separately from its
  // viewport-size cache, which does not observe an inline-direction edit.
  await page.evaluate(async () => {
    await document.fonts.ready;
    await new Promise(resolve => requestAnimationFrame(resolve));
    document.querySelector('[data-slot=scroll-area-viewport]').dispatchEvent(new Event('scroll'));
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  });
}

async function read(page) {
  return page.evaluate(() => {
    const area = document.querySelector('[data-testid=area]');
    const viewport = area.querySelector('[data-slot=scroll-area-viewport]');
    const horizontal = area.querySelector('[data-testid=horizontal]');
    const thumb = horizontal.querySelector('[data-slot=scroll-area-thumb]');
    const box = el => {
      const {x, y, width, height} = el.getBoundingClientRect();
      return {x, y, width, height};
    };
    const dom = {
      railDirection: getComputedStyle(horizontal).direction,
      thumbDirection: getComputedStyle(thumb).direction,
      inlineStartMargin: getComputedStyle(thumb).marginInlineStart,
    };
    const state = {
      cssDirection: getComputedStyle(viewport).direction,
      rawScrollLeft: viewport.scrollLeft,
      offset: Math.abs(viewport.scrollLeft),
      edges: {
        xStart: viewport.hasAttribute('data-overflow-x-start'),
        xEnd: viewport.hasAttribute('data-overflow-x-end'),
      },
      horizontal: box(horizontal),
      thumb: box(thumb),
      content: box(area.querySelector('[data-testid=content]')),
    };
    return {dom, state};
  });
}

async function capture(style, mode, css, thumbCase) {
  const scene = 'rail-css-' + css + '-' + thumbCase;
  const prefix = 'artifacts/browser-scroll-area-' + style + '-' + mode + '-' + scene;
  const page = await browser.newPage({viewport: {width: 540, height: 320}});
  let navigations = 0;
  page.on('framenavigated', frame => {
    if (frame === page.mainFrame()) navigations++;
  });
  try {
    const query = new URLSearchParams({style, mode, css, context: css, bar: css});
    await page.goto(new URL('scroll-area-direction.html?' + query, server.resolvedUrls.local[0]).href);
    const rail = page.getByTestId('horizontal');
    const thumb = rail.locator('[data-slot=scroll-area-thumb]');
    await rail.waitFor();
    await thumb.evaluate((el, direction) => {
      el.style.marginLeft = '5px';
      el.style.marginRight = '16px';
      el.style.direction = direction;
    }, thumbCase === 'authored' ? css : '');
    let direction = other(css);
    const record = [];
    for (const op of phases) {
      if (op === 'initial' || op === 'rail-flip' || op === 'rail-reset') {
        if (op !== 'initial') direction = other(direction);
        await rail.evaluate((el, next) => { el.style.direction = next; }, direction);
      } else if (op === 'move' || op === 'move-reset') {
        await page.getByTestId('move').click();
      } else if (op === 'track') {
        const r = await rail.boundingBox(), t = await thumb.boundingBox();
        const x = t.x > r.x + 4 ? r.x + 3 : r.x + r.width - 3;
        await page.mouse.click(x, r.y + r.height / 2);
      } else if (op === 'drag') {
        const t = await thumb.boundingBox();
        const x = t.x + t.width / 2, y = t.y + t.height / 2;
        await page.mouse.move(x, y);
        await page.mouse.down();
        await page.mouse.move(x + 8, y);
        await page.mouse.up();
      }
      await refresh(page);
      const observed = await read(page);
      const thumbDirection = thumbCase === 'authored' ? css : direction;
      if (navigations !== 1 || observed.dom.railDirection !== direction ||
          observed.dom.thumbDirection !== thumbDirection ||
          observed.dom.inlineStartMargin !== (thumbDirection === 'rtl' ? '16px' : '5px')) {
        throw new Error('Fixture direction or navigation changed in ' + scene + ' ' + op);
      }
      const frame = prefix + '-' + op + '.png';
      await page.screenshot({path: path.join(repo, frame)});
      record.push({op, frame, ...observed});
    }
    console.log(style, mode, scene);
    return {style, mode, scene, phases: record};
  } finally {
    await page.close();
  }
}

try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ||
      'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: true,
  });
  await fs.mkdir(artifacts, {recursive: true});
  const reports = [];
  for (const style of ['nova', 'vega']) {
    for (const mode of ['light', 'dark']) {
      for (const css of ['ltr', 'rtl']) {
        for (const thumbCase of ['inherited', 'authored']) {
          reports.push(await capture(style, mode, css, thumbCase));
        }
      }
    }
  }
  const original = JSON.parse(await fs.readFile(
    path.join(repo, 'tests/fixtures/scroll-area-direction-browser.json'), 'utf8',
  ));
  const sources = {};
  for (const file of [...Object.keys(original.sources), 'reference/capture-scroll-area-rail-css.mjs']) {
    sources[file] = createHash('sha256').update(await fs.readFile(path.join(repo, file))).digest('hex');
  }
  const output = JSON.stringify({browser: await browser.version(), sources, reports}, null, 2);
  await fs.writeFile(path.join(artifacts, 'scroll-area-rail-css-browser.json'), output + '\n');
} finally {
  await browser?.close();
  await server.close();
}
