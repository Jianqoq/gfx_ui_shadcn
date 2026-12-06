import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate.mjs';

const root = import.meta.dirname;
const repo = path.resolve(root, '..');
const artifacts = path.join(repo, 'artifacts');
const server = await createServer({
  root,
  configFile: path.join(root, 'vite.config.mjs'),
  cacheDir: path.join(artifacts, '.vite-marker-focus'),
  optimizeDeps: {entries: ['marker.html']},
  server: {port: 4461, strictPort: true},
});
let browser;

try {
  await fs.mkdir(artifacts, {recursive: true});
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: true,
  });
  const reports = [];
  for (const scale of [1, 1.25, 1.5, 2]) {
    const page = await browser.newPage({viewport: {width: 328, height: 100}, deviceScaleFactor: scale});
    for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark']) {
      await page.goto('http://127.0.0.1:4461/marker.html?' + new URLSearchParams({style, mode}));
      const link = page.getByTestId('anchor-root');
      await link.waitFor({state: 'attached'});
      await link.evaluate(el => {
        const parent = el.closest('main');
        parent.replaceChildren(el);
        Object.assign(parent.style, {
          width: '328px', height: '100px', minHeight: '0', padding: '0', display: 'block',
          position: 'relative',
        });
        Object.assign(el.style, {position: 'absolute', left: '29.25px', top: '34.5px', width: '222.5px'});
      });
      await page.evaluate(() => document.fonts.ready);
      const bounds = await link.boundingBox();
      for (const phase of ['rest', 'focus']) {
        if (phase === 'focus') {
          await page.keyboard.press('Tab');
          if (!await link.evaluate(el => el.matches(':focus-visible'))) {
            throw Error('The authored Marker link did not receive keyboard focus');
          }
        }
        const frame = 'browser-marker-focus-' + style + '-' + mode + '-' + scale * 100 + '-' + phase + '.png';
        const image = await page.screenshot({path: path.join(artifacts, frame)});
        reports.push({
          style, mode, scale, phase, bounds, frame,
          sha256: createHash('sha256').update(image).digest('hex'),
        });
      }
    }
    await page.close();
  }
  const inputs = [
    'reference/marker.html', 'reference/marker.tsx', 'reference/capture-marker-focus.mjs',
    'upstream/base/marker.tsx', 'upstream/styles/nova.css', 'upstream/styles/vega.css',
    'upstream/themes.ts', 'reference/generated/reference.css', 'assets/Inter.ttf',
  ];
  const sources = Object.fromEntries(await Promise.all(inputs.map(async file =>
    [file, createHash('sha256').update(await fs.readFile(path.join(repo, file))).digest('hex')])));
  await fs.writeFile(path.join(artifacts, 'marker-focus-browser.json'), JSON.stringify({sources, reports}, null, 2) + '\n');
  console.log(reports.length, 'browser Marker focus frames');
} finally {
  await browser?.close();
  await server.close();
}
