import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import test from 'node:test';
import { chromium, errors } from 'playwright-core';
import { createDirectionServer } from './capture-scroll-area-direction.mjs';

test('reference generation cannot reset an active RTL scroll capture', async t => {
  const server = await createDirectionServer();
  t.after(() => server.close());
  await server.listen();

  const browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: true,
  });
  t.after(() => browser.close());
  const page = await browser.newPage({ viewport: { width: 540, height: 320 } });
  const url = new URL('scroll-area-direction.html?css=rtl&context=ltr&bar=ltr', server.resolvedUrls.local[0]);
  await page.goto(url.href);
  const viewport = page.locator('[data-slot=scroll-area-viewport]');
  await page.getByTestId('move').click();
  await page.getByTestId('context').click();
  await page.locator('main[data-context=rtl]').waitFor();
  const before = await viewport.evaluate(element => element.scrollLeft);
  assert.equal(before, -61);

  const navigation = page.waitForEvent('framenavigated', {
    predicate: frame => frame === page.mainFrame(),
    timeout: 1200,
  }).then(() => true, error => {
    if (!(error instanceof errors.TimeoutError)) throw error;
    return false;
  });
  // Regeneration rewrites this module even when the pinned source bytes are identical.
  const modulePath = path.join(import.meta.dirname, 'generated/nova/scroll-area.tsx');
  await fs.writeFile(modulePath, await fs.readFile(modulePath));
  const reloaded = await navigation;
  assert.equal(await viewport.evaluate(element => element.scrollLeft), before,
    'a reload reset the negative offset during the capture');
  assert.equal(reloaded, false);
});
