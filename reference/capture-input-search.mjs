import fs from 'node:fs/promises'
import path from 'node:path'
import { createHash } from 'node:crypto'
import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import './generate.mjs'

const root = path.resolve(import.meta.dirname, '..')
const out = path.join(root, 'artifacts/input-search')
await fs.mkdir(out, { recursive: true })
const server = await createServer({
  root: import.meta.dirname,
  configFile: path.join(import.meta.dirname, 'vite.config.mjs'),
  cacheDir: path.join(out, '.vite'),
  server: { port: 4278, strictPort: true },
  optimizeDeps: { include: ['@base-ui/react/input'], entries: [path.join(import.meta.dirname, 'input-types.html')] },
})

let browser
try {
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.SHADCN_CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    headless: false,
  })
  const page = await browser.newPage({ viewport: { width: 900, height: 180 } })
  const cdp = await page.context().newCDPSession(page)
  const errors = []
  page.on('pageerror', error => errors.push(error))
  const profiles = []
  for (const [style, mode, dir, availability] of [
    ['nova', 'light', 'ltr', 'editable'], ['vega', 'dark', 'rtl', 'editable'],
    ['nova', 'dark', 'ltr', 'readonly'], ['vega', 'light', 'ltr', 'disabled'],
  ]) {
    const query = new URLSearchParams({ type: 'search', style })
    if (availability !== 'editable') query.set(availability, 'true')
    await page.goto(`http://localhost:4278/input-types.html?${query}`)
    await page.waitForFunction(() => !!window.setInput)
    await page.evaluate(async ({ style, mode, dir }) => {
      const { installDocumentTheme } = await import('/document-theme.ts')
      installDocumentTheme(style, mode)
      document.documentElement.dir = dir
      const form = document.querySelector('form')
      Object.assign(form.style, { width: '280px', position: 'absolute', left: '24px', top: '24px' })
      const input = form.elements.input
      window.entries = []
      let previous = 'market'
      for (const type of ['input', 'search', 'submit']) {
        form.addEventListener(type, event => {
          if (type === 'submit') event.preventDefault()
          if (type !== 'input' || input.value !== previous) window.entries.push([type, input.value])
          previous = input.value
        }, true)
      }
      window.setInput(previous)
    }, { style, mode, dir })
    await page.waitForFunction(() => document.querySelector('input').value === 'market')
    await page.evaluate(async () => {
      await document.fonts.ready
      // Installing the document theme can start the source input's color transition.
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
      await Promise.all(document.getAnimations().map(animation => animation.finished))
    })
    await page.mouse.move(500, 128)
    const { root: node } = await cdp.send('DOM.getDocument', { depth: -1, pierce: true })
    function findClear(node) {
      if (node.attributes?.includes('-webkit-search-cancel-button')) return node
      for (const child of [...(node.children ?? []), ...(node.shadowRoots ?? [])]) {
        const found = findClear(child)
        if (found) return found
      }
    }
    const clear = findClear(node)
    if (!clear) throw Error('Chromium search shadow clear button is missing')
    const { model } = await cdp.send('DOM.getBoxModel', { nodeId: clear.nodeId })
    const [l, t, r, , , b] = model.border
    const steps = []
    const record = async name => steps.push({name, ...await page.evaluate(() => {
      const input = document.querySelector('input')
      return { value: input.value, focused: document.activeElement === input, events: window.entries.splice(0) }
    })})
    const prefix = path.join(out, `browser-${style}-${mode}-${dir}-${availability}`)
    await record('idle')
    await page.screenshot({ path: `${prefix}-idle.png` })
    await page.mouse.move((l+r)/2, (t+b)/2)
    await record('hover')
    await page.screenshot({ path: `${prefix}-hover.png` })
    await page.mouse.click((l+r)/2, (t+b)/2)
    await record('click')
    await page.keyboard.press('Control+z')
    await record('undo-clear')
    if (availability === 'editable') {
      await page.keyboard.type('s')
      await record('type')
    }
    await page.keyboard.press('Enter')
    if (availability !== 'disabled') {
      await page.waitForFunction(() => window.entries.some(entry => entry[0] === 'search'))
    }
    await record('enter')
    await page.keyboard.press('Escape')
    await record('escape')
    await page.keyboard.press('Escape')
    await record('escape-again')
    profiles.push({ style, mode, dir, availability, clearBox: [l, t, r-l, b-t], steps })
  }
  if (errors.length) throw new AggregateError(errors)
  const files = [
    'upstream/base/input.tsx', 'upstream/styles/nova.css', 'upstream/styles/vega.css',
    'reference/generated/nova/input.tsx', 'reference/generated/vega/input.tsx',
    'reference/input-types.tsx', 'reference/package-lock.json', 'reference/capture-input-search.mjs',
  ]
  const sources = Object.fromEntries(await Promise.all(files.map(async file => [file,
    createHash('sha256').update(await fs.readFile(path.join(root, file))).digest('hex'),
  ])))
  await fs.writeFile(path.join(root, 'tests/fixtures/input-search-browser.json'),
    JSON.stringify({ chromium: browser.version(), sources, profiles }, null, 2) + '\n')
} finally {
  await browser?.close()
  await server.close()
}
