import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import fs from 'node:fs/promises'
import path from 'node:path'
import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import './generate.mjs'

const root = import.meta.dirname
const repo = path.resolve(root, '..')
const output = path.join(repo, 'artifacts/kbd-input-group')
const port = 4282
const cases = ['direct', 'nested', 'group', 'slot-only', 'mixed']
await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root, configFile: path.join(root, 'vite.config.mjs'), cacheDir: path.join(output, '.vite'),
  server: { port, strictPort: true }, optimizeDeps: { entries: ['kbd-input-group.html'] },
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
    const page = await browser.newPage({ viewport: { width: 360, height: 340 }, deviceScaleFactor: 1 })
    try {
      const errors = []
      page.on('pageerror', error => errors.push(error.message))
      await page.goto(`http://127.0.0.1:${port}/kbd-input-group.html?style=${style}&mode=${mode}`)
      await page.getByTestId('direct').waitFor()
      await page.evaluate(() => document.fonts.ready)
      const states = []
      for (const [phase, radius] of [['initial', 5], ['changed', 7]]) {
        const parts = await page.evaluate(cases => Object.fromEntries(cases.map(name => {
          const group = document.querySelector(`[data-testid="${name}"]`)
          const origin = group.getBoundingClientRect()
          const value = id => group.querySelector(`[data-testid="${id}"]`)
          const box = node => {
            const { x, y, width, height } = node.getBoundingClientRect()
            return [x - origin.x, y - origin.y, width, height]
          }
          const boxes = Object.fromEntries(['input', 'addon', 'hint-group', 'key', 'placeholder', 'action']
            .map(id => [id, value(id)]).filter(([, node]) => node).map(([id, node]) => [id, box(node)]))
          const radii = Object.fromEntries(['hint-group', 'key'].map(id => [id, value(id)])
            .filter(([, node]) => node).map(([id, node]) => [id, parseFloat(getComputedStyle(node).borderTopLeftRadius)]))
          return [name, { boxes, radii, margin: parseFloat(getComputedStyle(value('addon')).marginRight) }]
        })), cases)
        assert.equal(parts.direct.radii.key, radius)
        assert.equal(parts.group.radii['hint-group'], radius)
        assert.equal(parts.group.radii.key, radius === 5 ? 6 : 7.2)
        assert.equal(parts.direct.margin, -2.4)
        assert.equal(parts.group.margin, -2.4)
        assert.equal(parts['slot-only'].margin, 0)
        assert.equal(parts.nested.margin, 0)
        assert.equal(parts.mixed.margin, -2.4)
        states.push({ phase, parts })
        await page.screenshot({ path: path.join(output, `browser-${style}-${mode}-${phase}.png`) })
        if (phase === 'initial') await page.getByTestId('toggle').click()
      }
      const area = await page.getByTestId('direct').getByTestId('key').boundingBox()
      await page.mouse.click(area.x + area.width / 2, area.y + area.height / 2)
      assert.equal(await page.evaluate(() => document.activeElement.getAttribute('aria-label')), 'direct')
      assert.deepEqual(errors, [])
      profiles.push({ style, mode, states })
    } finally {
      await page.close()
    }
  }
  const files = [
    'upstream/base/button.tsx', 'upstream/base/kbd.tsx', 'upstream/base/input-group.tsx', 'upstream/styles/nova.css',
    'upstream/styles/vega.css', 'reference/kbd-input-group.tsx', 'reference/kbd-input-group.html',
    'reference/capture-kbd-input-group.mjs', 'reference/generate.mjs',
    'reference/document-theme.ts', 'reference/package-lock.json',
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [file,
    createHash('sha256').update(await fs.readFile(path.join(repo, file))).digest('hex'),
  ])))
  await fs.writeFile(path.join(repo, 'tests/fixtures/kbd-input-group-browser.json'),
    JSON.stringify({ chromium: browser.version(), sources, profiles }, null, 2) + '\n')
  console.log('Four installed Chromium Input Group shortcut profiles captured with live slot and radius changes')
} finally {
  await browser?.close()
  await server.close()
}
