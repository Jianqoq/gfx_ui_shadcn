import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import fs from 'node:fs/promises'
import path from 'node:path'
import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import './generate.mjs'

const root = import.meta.dirname
const repo = path.resolve(root, '..')
const output = path.join(repo, 'artifacts/marker-content-links')
const port = 4284
const links = ['direct', 'nested', 'role']
await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root, configFile: path.join(root, 'vite.config.mjs'), cacheDir: path.join(output, '.vite'),
  server: { port, strictPort: true }, optimizeDeps: { entries: ['marker-content-links.html'] },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.SHADCN_CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: false,
  })
  const profiles = []
  for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark']) {
    const page = await browser.newPage({ viewport: { width: 360, height: 220 }, deviceScaleFactor: 1 })
    try {
      const errors = []
      page.on('pageerror', error => errors.push(error.message))
      await page.goto(`http://127.0.0.1:${port}/marker-content-links.html?style=${style}&mode=${mode}`)
      await page.getByTestId('direct').waitFor()
      await page.evaluate(() => document.fonts.ready)
      const frames = []
      for (const phase of ['rest', ...links]) {
        if (phase === 'rest') await page.mouse.move(348, 208)
        else await page.getByTestId(phase).hover()
        const parts = await page.evaluate(links => Object.fromEntries(links.map(id => {
          const node = document.querySelector(`[data-testid="${id}"]`)
          const { x, y, width, height } = node.getBoundingClientRect()
          const css = getComputedStyle(node)
          return [id, { box: { x, y, width, height }, align: css.textAlign,
            decoration: css.textDecorationLine, offset: css.textUnderlineOffset, color: css.color }]
        })), links)
        assert.equal(parts.direct.decoration, 'underline')
        assert.equal(parts.direct.offset, '3px')
        assert.equal(parts.nested.decoration, 'none')
        assert.equal(parts.role.decoration, 'none')
        frames.push({ phase, parts })
        await page.screenshot({ path: path.join(output, `browser-${style}-${mode}-${phase}.png`) })
      }
      assert.notEqual(frames[0].parts.direct.color, frames[1].parts.direct.color)
      assert.equal(frames[0].parts.nested.color, frames[2].parts.nested.color)
      assert.equal(frames[0].parts.role.color, frames[3].parts.role.color)
      await page.keyboard.press('Tab')
      assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), 'direct')
      await page.keyboard.press('Enter')
      assert.equal(await page.getByTestId('count').textContent(), '1')
      await page.getByTestId('nested').click()
      assert.equal(await page.getByTestId('count').textContent(), '2')
      assert.deepEqual(errors, [])
      profiles.push({ style, mode, frames })
    } finally {
      await page.close()
    }
  }
  const files = [
    'upstream/base/marker.tsx', 'upstream/styles/nova.css', 'upstream/styles/vega.css',
    'reference/marker-content-links.html', 'reference/marker-content-links.tsx',
    'reference/capture-marker-content-links.mjs', 'reference/document-theme.ts',
    'reference/generate.mjs', 'reference/package-lock.json',
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [file,
    createHash('sha256').update(await fs.readFile(path.join(repo, file))).digest('hex'),
  ])))
  await fs.writeFile(path.join(repo, 'tests/fixtures/marker-content-links-browser.json'),
    JSON.stringify({ chromium: browser.version(), sources, profiles }, null, 2) + '\n')
  console.log('Installed Chromium MarkerContent link rules passed all four profiles')
} finally {
  await browser?.close()
  await server.close()
}
