import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import fs from 'node:fs/promises'
import path from 'node:path'
import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import './generate.mjs'

const root = import.meta.dirname
const repo = path.resolve(root, '..')
const output = path.join(repo, 'artifacts/input-group-direction')
const port = 4279
await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root, configFile: path.join(root, 'vite.config.mjs'), cacheDir: path.join(output, '.vite'),
  server: { port, strictPort: true }, optimizeDeps: { entries: ['input-group-direction.html'] },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.SHADCN_CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: false,
  })
  const page = await browser.newPage({ viewport: { width: 900, height: 180 } })
  const profiles = []
  for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark']) {
    await page.goto(`http://127.0.0.1:${port}/input-group-direction.html?${new URLSearchParams({ style, mode })}`)
    await page.getByTestId('group').waitFor()
    await page.evaluate(() => document.fonts.ready)
    await page.keyboard.press('Tab')
    const states = []
    for (const [phase, dir] of [['initial', 'ltr'], ['mirrored', 'rtl'], ['restored', 'ltr']]) {
      const state = await page.evaluate(({ phase, dir }) => {
        document.getElementById('direction').dir = dir
        const group = document.querySelector('[data-testid="group"]')
        const origin = group.getBoundingClientRect()
        const parts = Object.fromEntries(Array.from(group.querySelectorAll('[data-testid]'), node => {
          const r = node.getBoundingClientRect()
          const s = getComputedStyle(node)
          return [node.dataset.testid, {
            box: [r.x - origin.x, r.y - origin.y, r.width, r.height],
            padding: [parseFloat(s.paddingLeft), parseFloat(s.paddingRight)],
            margin: [parseFloat(s.marginLeft), parseFloat(s.marginRight)],
          }]
        }))
        return { phase, group: [origin.width, origin.height], parts, focused: document.activeElement.dataset.testid }
      }, { phase, dir })
      assert.equal(state.focused, 'query')
      assert.equal(state.parts.prefix.box[0] > state.parts.suffix.box[0], dir === 'rtl')
      assert.equal(state.parts.first.box[0] > state.parts.second.box[0], dir === 'rtl')
      states.push(state)
      await page.screenshot({ path: path.join(output, `browser-${style}-${mode}-${phase}.png`), animations: 'disabled' })
    }
    await page.keyboard.press('Tab')
    assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), 'action')
    await page.getByTestId('first').click()
    assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), 'query')
    await page.keyboard.press('Escape')
    assert.equal(await page.getByTestId('query').inputValue(), '')
    profiles.push({ style, mode, states })
  }
  const files = [
    'upstream/base/input-group.tsx', 'upstream/base/input.tsx', 'upstream/styles/nova.css',
    'upstream/styles/vega.css', 'reference/input-group-direction.html',
    'reference/input-group-direction.tsx', 'reference/capture-input-group-direction.mjs',
    'reference/generate.mjs', 'reference/package-lock.json',
    'reference/generated/nova/input-group.tsx', 'reference/generated/vega/input-group.tsx',
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async name => [name,
    createHash('sha256').update(await fs.readFile(path.join(repo, name))).digest('hex'),
  ])))
  await fs.writeFile(path.join(repo, 'tests/fixtures/input-group-direction-browser.json'),
    JSON.stringify({ chromium: browser.version(), sources, profiles }, null, 2) + '\n')
} finally {
  await browser?.close()
  await server.close()
}
