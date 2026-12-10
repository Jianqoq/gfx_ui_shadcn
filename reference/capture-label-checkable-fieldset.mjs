import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import fs from 'node:fs/promises'
import path from 'node:path'
import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import './generate.mjs'

const root = import.meta.dirname
const repo = path.resolve(root, '..')
const output = path.join(repo, 'artifacts/label-checkable-fieldset')
const port = 4283
const cases = ['legend-checkbox', 'legend-switch', 'checkbox', 'switch', 'native-checkbox', 'native-switch']
await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root, configFile: path.join(root, 'vite.config.mjs'), cacheDir: path.join(output, '.vite'),
  server: { port, strictPort: true }, optimizeDeps: { entries: ['label-checkable-fieldset.html'] },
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
    const page = await browser.newPage({ viewport: { width: 460, height: 500 }, deviceScaleFactor: 1 })
    try {
      const errors = []
      page.on('pageerror', error => errors.push(error.message))
      await page.goto(`http://127.0.0.1:${port}/label-checkable-fieldset.html?style=${style}&mode=${mode}`)
      await page.getByTestId('switch').waitFor()
      await page.evaluate(() => document.fonts.ready)
      const states = []
      for (const [phase, action] of [['enabled', 'label'], ['disabled', 'label'], ['direct', 'control'], ['restored', 'label']]) {
        if (phase === 'disabled' || phase === 'restored') await page.getByTestId('toggle').click()
        const observations = []
        for (const id of cases) {
          const locator = page.getByTestId(action === 'label' ? `${id}-caption` : id)
          const box = await locator.boundingBox()
          await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2)
          observations.push(await page.evaluate(id => {
            const control = document.querySelector(`[data-testid="${id}"]`)
            const label = document.querySelector(`[data-testid="${id}-label"]`)
            return {
              id,
              checked: control.getAttribute('aria-checked') === 'true',
              focus: document.activeElement.dataset.testid ?? '',
              changes: window.checkableLabelChanges[id] || 0,
              labelTargetDisabled: label.control.matches(':disabled'),
            }
          }, id))
        }
        states.push({ phase, observations })
        await page.screenshot({
          path: path.join(output, `browser-${style}-${mode}-${phase}.png`),
          animations: 'disabled',
        })
      }
      for (const record of states[1].observations) {
        if (record.id.startsWith('legend-')) {
          assert.equal(record.labelTargetDisabled, false)
          assert.equal(record.changes, 2)
        } else {
          assert.equal(record.labelTargetDisabled, true)
          assert.equal(record.changes, 1)
          assert.notEqual(record.focus, record.id)
        }
      }
      for (const id of ['checkbox', 'switch']) {
        const direct = states[2].observations.find(row => row.id === id)
        assert.equal(direct.labelTargetDisabled, true)
        assert.equal(direct.focus, id)
        assert.equal(direct.changes, 2)
      }
      assert.deepEqual(errors, [])
      profiles.push({ style, mode, states })
    } finally {
      await page.close()
    }
  }
  const files = [
    'upstream/base/button.tsx', 'upstream/base/checkbox.tsx', 'upstream/base/field.tsx',
    'upstream/base/label.tsx', 'upstream/base/switch.tsx', 'upstream/styles/nova.css',
    'upstream/styles/vega.css', 'reference/capture-label-checkable-fieldset.mjs',
    'reference/label-checkable-fieldset.tsx', 'reference/label-checkable-fieldset.html',
    'reference/document-theme.ts', 'reference/generate.mjs', 'reference/package-lock.json',
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [file,
    createHash('sha256').update(await fs.readFile(path.join(repo, file))).digest('hex'),
  ])))
  await fs.writeFile(path.join(repo, 'tests/fixtures/label-checkable-fieldset-browser.json'),
    JSON.stringify({ chromium: browser.version(), sources, profiles }, null, 2) + '\n')
  console.log('Installed Chromium Label/FieldSet: 96 trusted clicks over four profiles')
} finally {
  await browser?.close()
  await server.close()
}
