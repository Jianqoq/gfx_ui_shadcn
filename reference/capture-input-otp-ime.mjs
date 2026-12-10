import { createHash } from 'node:crypto'
import fs from 'node:fs/promises'
import path from 'node:path'
import { chromium } from 'playwright-core'
import { createServer } from 'vite'
import './generate.mjs'

const root = import.meta.dirname
const repo = path.join(root, '..')
const output = path.join(repo, 'artifacts/input-otp-ime')
const entry = 'reference/input-otp-deps/node_modules/input-otp/dist/index.mjs'
const port = 4199
await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root, configFile: path.join(root, 'vite.config.mjs'), cacheDir: path.join(output, '.vite'),
  server: { port, strictPort: true }, optimizeDeps: { entries: ['input-otp.html'] },
  resolve: { alias: { 'input-otp': path.join(repo, entry) } },
})

const steps = [
  ['focus', 'focus'],
  ['invalid-preedit', 'preedit', 'に'],
  ['invalid-update', 'preedit', '日本'],
  ['invalid-commit', 'commit', '日本'],
  ['digit-preedit', 'preedit', '1'],
  ['digit-update', 'preedit', '12'],
  ['cancel', 'preedit', ''],
  ['digit-reentry', 'preedit', '34'],
  ['digit-commit', 'commit', '345'],
  ['length-bound', 'preedit', '67890'],
]
const screenshots = new Set(['invalid-preedit', 'digit-update', 'length-bound'])
let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.SHADCN_CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: false,
  })
  const profiles = []
  for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark']) {
    const page = await browser.newPage({ viewport: { width: 600, height: 240 } })
    try {
      const errors = []
      page.on('pageerror', error => errors.push(error))
      const cdp = await page.context().newCDPSession(page)
      const query = new URLSearchParams({ style, mode })
      await page.goto(`http://127.0.0.1:${port}/input-otp.html?${query}`)
      await page.waitForFunction(() => window.otpFixture)
      await page.evaluate(() => document.fonts.ready)
      const states = []
      for (const [phase, op, text] of steps) {
        if (op === 'focus') await page.keyboard.press('Tab')
        else if (op === 'preedit') {
          await cdp.send('Input.imeSetComposition', { text, selectionStart: text.length, selectionEnd: text.length })
        } else await cdp.send('Input.insertText', { text })
        const state = await page.locator('[data-slot="input-otp"]').evaluate(async input => {
          for (let i = 0; i < 4; ++i) await new Promise(resolve => requestAnimationFrame(resolve))
          const cells = [...document.querySelectorAll('[data-slot="input-otp-slot"]')]
          const active = cells.flatMap((slot, i) => slot.dataset.active === 'true' ? [i] : [])
          const caret = cells.findIndex(slot => slot.querySelector('.animate-caret-blink'))
          return {
            value: input.value, focused: document.activeElement === input,
            selection: [input.selectionStart, input.selectionEnd, input.selectionDirection],
            slots: cells.map(slot => slot.textContent), active, caret: caret >= 0 ? caret : null,
            submitted: new FormData(input.form).get('otp'),
            changes: [...window.otpFixture.changes], completions: [...window.otpFixture.completions],
          }
        })
        states.push({ phase, op, text, ...state })
        if (screenshots.has(phase)) {
          await page.screenshot({ path: path.join(output, `browser-${style}-${mode}-${phase}.png`), animations: 'disabled' })
        }
      }
      if (errors.length) throw new AggregateError(errors)
      profiles.push({ style, mode, states })
    } finally {
      await page.close()
    }
  }
  const files = [
    entry, 'reference/input-otp-deps/package-lock.json', 'upstream/base/input-otp.tsx',
    'upstream/styles/nova.css', 'upstream/styles/vega.css', 'reference/generate.mjs',
    'reference/input-otp.html', 'reference/input-otp.tsx', 'reference/capture-input-otp-ime.mjs',
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [file,
    createHash('sha256').update(await fs.readFile(path.join(repo, file))).digest('hex'),
  ])))
  await fs.writeFile(path.join(repo, 'tests/fixtures/input-otp-ime-browser.json'),
    JSON.stringify({ chromium: browser.version(), sources, profiles }, null, 2) + '\n')
} finally {
  await browser?.close()
  await server.close()
}
