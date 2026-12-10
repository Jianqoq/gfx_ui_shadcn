import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import fs from 'node:fs/promises'
import path from 'node:path'
import { chromium } from 'playwright-core'
import { createServer } from 'vite'
import './generate.mjs'

const root = import.meta.dirname
const repo = path.resolve(root, '..')
const output = path.join(repo, 'artifacts/kbd-tooltip')
const port = 4281
await fs.mkdir(output, { recursive: true })
const server = await createServer({
  root, configFile: path.join(root, 'vite.config.mjs'), cacheDir: path.join(output, '.vite'),
  server: { port, strictPort: true }, optimizeDeps: { entries: ['kbd-tooltip.html'] },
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
    const page = await browser.newPage({ viewport: { width: 360, height: 240 }, deviceScaleFactor: 1 })
    try {
      const errors = []
      page.on('pageerror', error => errors.push(error.message))
      await page.goto(`http://127.0.0.1:${port}/kbd-tooltip.html?style=${style}&mode=${mode}`)
      await page.getByTestId('key').waitFor()
      await page.evaluate(() => document.fonts.ready)
      await page.addStyleTag({ content: '[data-testid="popup"] { animation: none !important; }' })
      const states = []
      for (const [phase, rightPadding] of [['compact', 6], ['ordinary', 12], ['restored', 6]]) {
        await page.waitForFunction(rightPadding => {
          const popup = document.querySelector('[data-testid="popup"]')
          const { x, width } = popup.getBoundingClientRect()
          return parseFloat(getComputedStyle(popup).paddingRight) === rightPadding
            && Math.abs(x + width / 2 - 172) <= 0.51
        }, rightPadding)
        const frame = await page.evaluate(phase => {
          const read = id => document.querySelector(`[data-testid="${id}"]`)
          const boxes = Object.fromEntries(['popup', 'lead', 'group', 'key'].map(id => {
            const { x, y, width, height } = read(id).getBoundingClientRect()
            return [id, [x, y, width, height]]
          }))
          return {
            phase, boxes,
            rightPadding: parseFloat(getComputedStyle(read('popup')).paddingRight),
            keyBackground: getComputedStyle(read('key')).backgroundColor,
            foreground: getComputedStyle(read('key')).color,
            popupText: getComputedStyle(read('popup')).color,
          }
        }, phase)
        assert.equal(frame.rightPadding, rightPadding)
        assert.equal(frame.foreground, frame.popupText)
        states.push(frame)
        await page.screenshot({ path: path.join(output, `browser-${style}-${mode}-${phase}.png`) })
        if (phase !== 'restored') await page.getByTestId('toggle').click()
      }
      assert.deepEqual(states[0].boxes, states[2].boxes)
      assert.deepEqual(errors, [])
      profiles.push({ style, mode, states })
    } finally {
      await page.close()
    }
  }
  const files = [
    'upstream/base/kbd.tsx', 'upstream/base/tooltip.tsx', 'upstream/styles/nova.css',
    'upstream/styles/vega.css', 'reference/kbd-tooltip.tsx', 'reference/kbd-tooltip.html',
    'reference/capture-kbd-tooltip.mjs', 'reference/generate.mjs',
    'reference/document-theme.ts', 'reference/package-lock.json',
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [file,
    createHash('sha256').update(await fs.readFile(path.join(repo, file))).digest('hex'),
  ])))
  await fs.writeFile(path.join(repo, 'tests/fixtures/kbd-tooltip-browser.json'),
    JSON.stringify({ chromium: browser.version(), sources, profiles }, null, 2) + '\n')
  console.log('Four installed Chromium tooltip profiles matched all three live shortcut states')
} finally {
  await browser?.close()
  await server.close()
}
