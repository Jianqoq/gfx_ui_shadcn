// Probe actual wheel defaults separately from Base UI's explicit rail listeners.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import fs from 'node:fs/promises';
import path from 'node:path';
import {chromium} from 'playwright-core';
import {createServer} from 'vite';
import './generate-scroll-area.mjs';

const root = import.meta.dirname;
const repo = path.resolve(root, '..');
const fixture = 'tests/fixtures/scroll-area-wheel-routing.json';
const cases = JSON.parse(await fs.readFile(path.join(repo, fixture)));
assert(cases.length > 0 && new Set(cases.map(c => c.id)).size === cases.length);
const exe = process.argv[2] && path.resolve(process.argv[2]);
const server = await createServer({
  root, configFile: path.join(root, 'vite.config.mjs'),
  cacheDir: path.join(repo, 'artifacts/.vite-scroll-area-wheel-routing'),
  server: {watch: null, ws: false},
  optimizeDeps: {entries: ['scroll-area-focus.html'], include: ['@base-ui/react/scroll-area', '@base-ui/react/direction-provider']},
});

async function exercise(page, style, mode, scenario) {
  const url = new URL('scroll-area-focus.html', server.resolvedUrls.local[0]);
  url.search = new URLSearchParams({style, mode, case: scenario.fixture ?? 'covers-viewport'});
  await page.goto(url.href);
  const view = page.getByTestId('outer').locator(':scope > [data-slot=scroll-area-viewport]');
  const read = () => page.evaluate(async () => {
    await new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)));
    return window.viewports.map(v => [v.scrollLeft, v.scrollTop]);
  });
  await view.evaluate(async (outer, scenario) => {
    await document.fonts.ready;
    const inner = outer.querySelector('[data-testid=inner] > [data-slot=scroll-area-viewport]');
    window.viewports = inner ? [outer, inner] : [outer];
    outer.focus({preventScroll: true});
    outer.scrollTo(...scenario.outer);
    if (inner) inner.scrollTo(...scenario.inner);
    document.addEventListener('wheel', e => {
      const rail = e.target.closest('[data-slot=scroll-area-scrollbar]');
      window.wheel = {
        delta: [e.deltaX, e.deltaY], shift: e.shiftKey,
        target: rail ? rail.dataset.orientation : inner?.contains(e.target) ? 'inner' : 'outer',
      };
    }, {capture: true, once: true, passive: true});
  }, scenario);
  assert.deepEqual(await read(), [scenario.outer, scenario.inner].filter(Boolean), scenario.id);
  await page.mouse.move(...scenario.point);
  if (scenario.shift) await page.keyboard.down('Shift');
  await page.mouse.wheel(...scenario.wheel);
  await page.waitForFunction(() => window.wheel);
  if (scenario.shift) await page.keyboard.up('Shift');
  assert.deepEqual(await page.evaluate(() => window.wheel), {
    delta: scenario.wheel, shift: !!scenario.shift, target: scenario.target ?? 'outer',
  }, scenario.id);
  assert.deepEqual(await read(), scenario.settled, scenario.id);
  assert(await view.evaluate(v => document.activeElement === v), scenario.id);
}

let browser;
const profiles = [];
try {
  await server.listen();
  browser = await chromium.launch({channel: 'chrome', headless: true});
  for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark']) {
    const page = await browser.newPage({viewport: {width: 540, height: 320}});
    for (const scenario of cases) await exercise(page, style, mode, scenario);
    await page.close();
    profiles.push({style, mode, cases: cases.length});
    console.log(style, mode, cases.length, 'Chromium paths matched');
  }
} finally {
  await browser?.close();
  await server.close();
}

if (exe) {
  for (const {style, mode} of profiles) {
    for (const {id} of cases) {
      const output = execFileSync(exe, [], {
        cwd: repo, windowsHide: true, timeout: 30000, encoding: 'utf8',
        env: {...process.env, SHADCN_CAPTURE: '1', SHADCN_STYLE: style, SHADCN_MODE: mode,
          SHADCN_SCROLL_KEYBOARD_WHEEL: id},
      });
      assert(output.includes(id + ' reached '), 'Missing native result for ' + id);
    }
    console.log(style, mode, cases.length, 'Windows paths matched');
  }
  const hash = async file => createHash('sha256').update(await fs.readFile(file)).digest('hex');
  const files = [fixture, 'tests/fixtures/scroll-area-focus-cases.json', 'Cargo.lock',
    'upstream/base/scroll-area.tsx', 'reference/package-lock.json', 'reference/generate-scroll-area.mjs',
    'reference/capture-scroll-area-wheel-routing.mjs', 'reference/scroll-area-focus.tsx',
    'examples/scroll_area_focus.rs', 'examples/support/scroll_area_keyboard_wheel.rs',
    'src/scroll_area.rs', 'src/scroll_area/area/input.rs', 'src/scroll_area/model.rs', 'src/scroll_area/rails/wheel.rs'];
  const sources = Object.fromEntries(await Promise.all(files.map(async f => [f, await hash(path.join(repo, f))])));
  const manifest = await fs.readFile(path.join(repo, 'Cargo.toml'), 'utf8');
  const renderer = manifest.match(/gfx_ui = .+rev = "([a-f0-9]{40})"/)[1];
  const report = {browser: browser.version(), renderer, profiles, matched: cases.map(c => c.id),
    sources, executable: await hash(exe)};
  await fs.writeFile(path.join(repo, 'artifacts/scroll-area-wheel-routing.json'), JSON.stringify(report, null, 2) + '\n');
}
