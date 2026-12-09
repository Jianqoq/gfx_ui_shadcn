import fs from 'node:fs/promises';
import path from 'node:path';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate-scroll-area.mjs';

const root = import.meta.dirname;
const repo = path.resolve(root, '..');
const server = await createServer({
  root,
  configFile: path.join(root, 'vite.config.mjs'),
  configLoader: 'runner',
  cacheDir: path.join(repo, 'artifacts/.vite-scroll-area-outline'),
  server: {port: 0, watch: null, ws: false},
  optimizeDeps: {
    entries: ['scroll-area-style.html'],
    include: ['@base-ui/react/scroll-area', '@base-ui/react/direction-provider', '@base-ui/react/button'],
  },
});

let browser;
try {
  await server.listen();
  const base = 'http://127.0.0.1:' + server.httpServer.address().port;
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: true,
  });
  await fs.mkdir(path.join(repo, 'artifacts'), {recursive: true});
  for (const style of ['nova', 'vega']) {
    for (const mode of ['light', 'dark']) {
      const page = await browser.newPage({viewport: {width: 540, height: 320}});
      const prefix = 'artifacts/scroll-area-focus-ring-browser-' + style + '-' + mode;
      await page.goto(base + '/scroll-area-style.html?' + new URLSearchParams({style, mode, case: 'outline'}));
      const viewport = page.locator('[data-slot=scroll-area-viewport]');
      await viewport.waitFor();
      await page.evaluate(() => document.fonts.ready);
      const reports = [];
      for (const [phase, tab, ms] of [
        ['initial', false, null],
        ['focus-0', true, 0],
        ['focus-30', false, 30],
        ['focus-75', false, 75],
        ['focus-150', false, 150],
        ['blur-0', true, 0],
        ['blur-75', false, 75],
        ['blur-150', false, 150],
        ['pointer', false, null],
      ]) {
        if (tab) await page.keyboard.press('Tab');
        if (phase === 'pointer') await page.mouse.click(90, 75);
        const state = await viewport.evaluate(async (target, ms) => {
          const styles = () => getComputedStyle(target);
          // Flush the style change before retrieving this viewport's transition.
          void styles().boxShadow;
          let timing = null;
          if (ms !== null) {
            const animation = target.getAnimations().find(item => item.transitionProperty === 'box-shadow');
            if (!animation) throw new Error('Missing pinned viewport box-shadow transition');
            animation.pause();
            await animation.ready;
            animation.currentTime = ms;
            timing = animation.effect.getComputedTiming();
          }
          const {x, y, width, height} = target.getBoundingClientRect();
          const computed = styles();
          const state = {
            viewport: [x, y, width, height],
            focused: target === document.activeElement,
            focus_visible: target.matches(':focus-visible'),
            outline: [computed.outlineStyle, computed.outlineWidth],
            shadow: computed.boxShadow,
            easing: computed.transitionTimingFunction,
            duration_ms: timing?.duration ?? null,
          };
          return state;
        }, ms);
        const frame = prefix + '-' + phase + '.png';
        await page.screenshot({path: path.join(repo, frame)});
        reports.push({phase, ...state, frame});
      }
      await fs.writeFile(path.join(repo, prefix + '.json'), JSON.stringify({
        browser: await browser.version(), reports,
      }, null, 2) + '\n');
      await page.close();
      console.log(style, mode, reports.length, 'viewport focus frames');
    }
  }
} finally {
  await browser?.close();
  await server.close();
}
