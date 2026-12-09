import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {chromium} from 'playwright-core';
import {createDirectionServer} from './capture-scroll-area-direction.mjs';

const repo = path.resolve(import.meta.dirname, '..');
const fixture = 'tests/fixtures/scroll-area-fractional-cases.json';
const cases = JSON.parse(await fs.readFile(path.join(repo, fixture), 'utf8'));
const server = await createDirectionServer();
const phases = ['initial', 'move', 'rewind', 'h-track', 'h-drag', 'v-track', 'v-drag'];
const viewportSelector = '[data-slot=scroll-area-viewport]';
const verticalSelector = '[data-slot=scroll-area-scrollbar][data-orientation=vertical]';
const thumbSelector = '[data-slot=scroll-area-thumb]';
let browser;

async function refresh(viewport) {
  await viewport.evaluate(async el => {
    const frame = () => new Promise(resolve => requestAnimationFrame(resolve));
    await frame();
    el.dispatchEvent(new Event('scroll'));
    await frame();
    await frame();
  });
}

async function capture(style, mode, css, id, fixture) {
  const scene = 'fractional-' + css + '-' + id;
  const prefix = 'artifacts/browser-scroll-area-' + style + '-' + mode + '-' + scene;
  const page = await browser.newPage({viewport: {width: 540, height: 320}});
  let navigations = 0;
  page.on('framenavigated', frame => { if (frame === page.mainFrame()) navigations++; });
  try {
    const query = new URLSearchParams({style, mode, css, context: css, bar: css});
    await page.goto(new URL('scroll-area-direction.html?' + query, server.resolvedUrls.local[0]).href);
    const area = page.getByTestId('area');
    const viewport = area.locator(viewportSelector);
    const horizontal = area.getByTestId('horizontal');
    const vertical = area.locator(verticalSelector);
    await horizontal.waitFor();
    await vertical.waitFor();
    await page.evaluate(() => document.fonts.ready);
    await area.evaluate((root, config) => {
      const h = root.querySelector('[data-testid=horizontal]');
      const v = root.querySelector('[data-orientation=vertical][data-slot=scroll-area-scrollbar]');
      const body = root.querySelector('[data-testid=content]');
      const dimension = value => value === undefined ? '' : value + 'px';
      Object.assign(root.style, {
        left: dimension(config.left), width: dimension(config.area[0]), height: dimension(config.area[1]),
      });
      Object.assign(body.style, {width: dimension(config.content[0]), height: dimension(config.content[1])});
      Object.assign(h.style, {width: dimension(config.horizontal_width), height: dimension(config.horizontal_height)});
      Object.assign(v.style, {width: dimension(config.vertical_width), height: dimension(config.vertical_height)});
      if (config.thumb_width !== undefined) {
        h.querySelector('[data-slot=scroll-area-thumb]').style.width = dimension(config.thumb_width);
      }
      if (config.thumb_height !== undefined) {
        v.querySelector('[data-slot=scroll-area-thumb]').style.height = dimension(config.thumb_height);
      }
    }, fixture);
    // The first measurement can use a prior corner reservation. Let source layout
    // consume the new reservation before measuring the reference interaction.
    await refresh(viewport);
    const reports = [];
    for (const op of phases) {
      if (op === 'move' || op === 'rewind') {
        const offset = op === 'move' ? [css === 'rtl' ? -61 : 61, 137] : [0, 0];
        await viewport.evaluate((el, offset) => el.scrollTo(...offset), offset);
      } else if (op !== 'initial') {
        const alongX = op.startsWith('h'), drag = op.endsWith('drag');
        const track = alongX ? horizontal : vertical;
        const thumb = track.locator(thumbSelector);
        const b = await (drag ? thumb : track).boundingBox();
        const x = Math.round(b.x + b.width / 2), y = Math.round(b.y + b.height / 2);
        if (!drag) {
          const t = await thumb.boundingBox();
          if (x >= t.x && x < t.x + t.width && y >= t.y && y < t.y + t.height) {
            throw new Error('Intended track press hit the thumb in ' + scene + ' ' + op);
          }
        }
        await page.mouse.move(x, y);
        await page.mouse.down();
        if (drag) await page.mouse.move(x + (alongX ? 8 : 0), y + (alongX ? 0 : 8));
        await page.mouse.up();
      }
      await refresh(viewport);
      if (navigations !== 1) throw new Error('Unexpected navigation in ' + scene);
      const measured = await area.evaluate(root => {
        const viewport = root.querySelector('[data-slot=scroll-area-viewport]');
        const h = root.querySelector('[data-testid=horizontal]');
        const v = root.querySelector('[data-orientation=vertical][data-slot=scroll-area-scrollbar]');
        const ht = h.querySelector('[data-slot=scroll-area-thumb]');
        const vt = v.querySelector('[data-slot=scroll-area-thumb]');
        const corner = Array.from(root.children).find(
          node => node.style.position === 'absolute' && !node.hasAttribute('data-slot'),
        );
        const box = node => {
          const {x, y, width, height} = node.getBoundingClientRect();
          return {x, y, width, height};
        };
        return {
          state: {
            viewport: box(viewport),
            cssDirection: getComputedStyle(viewport).direction,
            rawScrollLeft: viewport.scrollLeft,
            scrollTop: viewport.scrollTop,
            offset: Math.abs(viewport.scrollLeft),
            edges: {
              xStart: viewport.hasAttribute('data-overflow-x-start'),
              xEnd: viewport.hasAttribute('data-overflow-x-end'),
            },
            horizontal: box(h),
            thumb: box(ht),
            vertical: box(v),
            'vertical-thumb': box(vt),
            corner: box(corner),
            content: box(root.querySelector('[data-testid=content]')),
          },
          dom: {
            client: [viewport.clientWidth, viewport.clientHeight],
            content: [viewport.scrollWidth, viewport.scrollHeight],
            rails: [[h.offsetWidth, h.offsetHeight], [v.offsetWidth, v.offsetHeight]],
            thumbs: [[ht.offsetWidth, ht.offsetHeight], [vt.offsetWidth, vt.offsetHeight]],
          },
        };
      });
      const frame = prefix + '-' + op + '.png';
      await page.screenshot({path: path.join(repo, frame)});
      reports.push({op, frame, ...measured});
    }
    console.log(style, mode, scene);
    return {style, mode, scene, phases: reports};
  } finally {
    await page.close();
  }
}

try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: true,
  });
  await fs.mkdir(path.join(repo,'artifacts'), {recursive: true});
  const reports = [];
  for (const style of ['nova','vega']) {
    for (const mode of ['light','dark']) {
      for (const css of ['ltr','rtl']) {
        for (const [id, dimensions] of Object.entries(cases)) {
          reports.push(await capture(style, mode, css, id, dimensions));
        }
      }
    }
  }
  const original = JSON.parse(await fs.readFile(
    path.join(repo,'tests/fixtures/scroll-area-direction-browser.json'), 'utf8',
  ));
  const sources = {};
  for (const file of [...Object.keys(original.sources), fixture, 'reference/capture-scroll-area-fractional.mjs']) {
    sources[file] = createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex');
  }
  const output = JSON.stringify({browser:await browser.version(),sources,reports},null,2);
  await fs.writeFile(path.join(repo,'artifacts/scroll-area-fractional-browser.json'), output + '\n');
} finally {
  await browser?.close();
  await server.close();
}
