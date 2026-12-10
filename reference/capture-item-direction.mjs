import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import fs from 'node:fs/promises'
import path from 'node:path'
import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import './generate.mjs'

const root = import.meta.dirname
const repo = path.resolve(root, '..')
const output = path.join(repo, 'artifacts/item-direction')
const port = 4280
await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root, configFile: path.join(root, 'vite.config.mjs'), cacheDir: path.join(output, '.vite'),
  server: { port, strictPort: true }, optimizeDeps: { entries: ['item-direction.html'] },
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
    for (const name of ['sections', 'link']) {
      const page = await browser.newPage({ viewport: { width: 760, height: 540 } })
      try {
        const errors = []
        page.on('pageerror', error => errors.push(error))
        const query = new URLSearchParams({ style, mode, case: name })
        await page.goto(`http://127.0.0.1:${port}/item-direction.html?${query}`)
        await page.getByTestId('item').waitFor()
        await page.evaluate(() => document.fonts.ready)
        const states = []
        const focus = name === 'link' ? 'item' : 'action'
        const record = async phase => {
          const state = await page.evaluate(phase => {
            const item = document.querySelector('[data-testid="item"]')
            const origin = item.getBoundingClientRect()
            const nodes = Array.from(item.querySelectorAll('[data-testid]'), node => [node.dataset.testid, node])
            for (const edge of ['header', 'footer']) {
              const section = item.querySelector(`[data-testid="${edge}"]`)
              if (section) nodes.push([`${edge}-first`, section.firstElementChild], [`${edge}-last`, section.lastElementChild])
            }
            const parts = Object.fromEntries(nodes.map(([id, node]) => {
              const { x, y, width, height } = node.getBoundingClientRect()
              return [id, [x - origin.x, y - origin.y, width, height]]
            }))
            return {
              phase, parts, size: [origin.width, origin.height], focused: document.activeElement.dataset.testid,
              activations: Number(document.querySelector('[data-testid="activation-count"]').textContent),
            }
          }, phase)
          assert.equal(state.focused, focus)
          states.push(state)
          return state
        }
        await page.keyboard.press('Tab')
        const initial = await record('ltr')
        await page.locator('main').evaluate(root => { root.dir = 'rtl' })
        const mirrored = await record('rtl')
        assert.ok(initial.parts.media[0] < initial.parts.content[0])
        assert.ok(mirrored.parts.media[0] > mirrored.parts.content[0])
        if (name === 'sections') {
          for (const edge of ['header', 'footer']) {
            assert.ok(initial.parts[`${edge}-first`][0] < initial.parts[`${edge}-last`][0])
            assert.ok(mirrored.parts[`${edge}-first`][0] > mirrored.parts[`${edge}-last`][0])
          }
        }
        await page.screenshot({ path: path.join(output, `browser-${style}-${mode}-${name}-rtl.png`), animations: 'disabled' })
        await page.keyboard.press('Enter')
        assert.equal((await record('keyboard')).activations, 1)
        await page.getByTestId(focus).click()
        assert.equal((await record('pointer')).activations, 2)
        await page.locator('main').evaluate(root => { root.dir = 'ltr' })
        assert.deepEqual((await record('restored')).parts, initial.parts)
        assert.deepEqual(errors, [])
        profiles.push({ style, mode, name, states })
      } finally {
        await page.close()
      }
    }
  }
  const files = [
    'upstream/base/item.tsx', 'upstream/styles/nova.css', 'upstream/styles/vega.css',
    'reference/items.tsx', 'reference/capture-item-direction.mjs', 'reference/generate.mjs',
    'reference/package-lock.json', 'tests/fixtures/item-cases.json',
    'reference/item-direction.html', 'reference/item-direction.tsx', 'reference/document-theme.ts',
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [file,
    createHash('sha256').update(await fs.readFile(path.join(repo, file))).digest('hex'),
  ])))
  await fs.writeFile(path.join(repo, 'tests/fixtures/item-direction-browser.json'),
    JSON.stringify({ chromium: browser.version(), sources, profiles }, null, 2) + '\n')
} finally {
  await browser?.close()
  await server.close()
}
