import fs from 'node:fs/promises'
import path from 'node:path'
import { createHash } from 'node:crypto'
import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import './generate.mjs'

const root = path.resolve(import.meta.dirname, '..')
const out = path.join(root, 'artifacts/input-types')
await fs.mkdir(out, { recursive: true })
const server = await createServer({
  root: import.meta.dirname,
  configFile: path.join(import.meta.dirname, 'vite.config.mjs'),
  cacheDir: path.join(out, '.vite'),
  server: { port: 4268, strictPort: true },
  optimizeDeps: { include: ['@base-ui/react/input'], entries: [path.join(import.meta.dirname, 'input-types.html')] },
})

const cases = {
  email: ['', '   ', ' user@example.com\r\n', 'x@y', 'name+tag@example.org', 'a$b@localhost',
    'a..b@example.org', 'x@-work.com', 'x@a-.com', 'x@a..com', 'foo@@x.com', '@test.com',
    'a@host:90', 'ü@example.com', 'person@bücher.example', 'a@例え.テスト', 'a@b,c@d',
    'x@' + 'a'.repeat(63), 'x@' + 'a'.repeat(64), 'x@a\u000B'],
  emails: ['', '   ', ' a@b  , \t b@c ', ' ,  ', 'a@b,', 'a@b,bad', 'a@bücher.example,c@d'],
  url: ['', '   ', '  https://example.com/a\r\nb ', 'https://例え.テスト/資料',
    'example.com', '/path', 'mailto:user@example.com', 'urn:isbn:0451450523', 'https://',
    'https://[::1]', 'https://example.com:99999', 'https://example.com/a b',
    'https://example.com/%xx', 'https://exa mple.com', 'https:example.com'],
  tel: ['', '+1 (555) 123-4567', ' office\r\n ext  ', 'x', '\t'],
}

let browser
try {
  await server.listen()
  const browserPath = process.env.SHADCN_CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe'
  browser = await chromium.launch({ executablePath: browserPath, headless: true })
  const page = await browser.newPage()
  const errors = []
  page.on('pageerror', error => errors.push(error))
  const reports = []
  const keyboard = []
  for (const [kind, values] of Object.entries(cases)) {
    for (const availability of ['optional', 'required', 'readonly', 'disabled']) {
      const query = new URLSearchParams({ type: kind === 'emails' ? 'email' : kind })
      if (kind === 'emails') query.set('multiple', 'true')
      if (availability !== 'optional') query.set('required', 'true')
      if (availability === 'readonly' || availability === 'disabled') query.set(availability, 'true')
      await page.goto(`http://127.0.0.1:4268/input-types.html?${query}`)
      await page.waitForFunction(() => typeof window.setInput === 'function')
      const entries = []
      for (const value of values) {
        await page.evaluate(text => window.setInput(text), value)
        await page.evaluate(() => new Promise(requestAnimationFrame))
        entries.push(await page.locator('input').evaluate((input, source) => ({
          source, display: input.value, entries: Array.from(new FormData(input.form).entries()),
          valid: input.checkValidity(), mismatch: input.validity.typeMismatch,
          missing: input.validity.valueMissing,
          parsedUrl: input.type === 'url' ? input.value === '' || URL.canParse(input.value) : null,
        }), value))
      }
      reports.push({ kind, availability, entries })
    }
  }
  for (const [kind, keys] of [
    ['email', [' ', 'a', '@', 'b', ' ', 'Backspace', ',']],
    ['emails', ['a', '@', 'b', ',', ' ', 'c', '@', 'd', ' ']],
    ['url', [' ', ':', ' ', 'Backspace']],
    ['tel', [' ', 'x', ' ']],
  ]) {
    const query = new URLSearchParams({ type: kind === 'emails' ? 'email' : kind })
    if (kind === 'emails') query.set('multiple', 'true')
    await page.goto(`http://127.0.0.1:4268/input-types.html?${query}`)
    const input = page.locator('input')
    await input.focus()
    const entries = []
    for (const key of keys) {
      await input.press(key === ' ' ? 'Space' : key)
      entries.push(await input.evaluate((node, key) => ({
        key, value: node.value, changes: Number(node.form.dataset.changes),
        entries: Array.from(new FormData(node.form).entries()),
        valid: node.checkValidity(),
      }), key))
    }
    keyboard.push({ kind, entries })
  }
  if (errors.length) throw new AggregateError(errors, 'The pinned Input fixture reported errors')
  const paths = ['reference/input-types.html', 'reference/input-types.tsx',
    'reference/capture-input-types.mjs', 'upstream/base/input.tsx',
    'reference/node_modules/@base-ui/react/input/Input.mjs']
  const sources = Object.fromEntries(await Promise.all(paths.map(async name => [
    name, createHash('sha256').update(await fs.readFile(path.join(root, name))).digest('hex'),
  ])))
  await fs.writeFile(path.join(out, 'browser.json'), JSON.stringify({ chromium: browser.version(), sources, reports, keyboard }, null, 2) + '\n')
  console.log(`${reports.reduce((sum, report) => sum + report.entries.length, 0)} official typed Input states`)
} finally {
  await browser?.close()
  await server.close()
}
