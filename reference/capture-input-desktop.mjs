import fs from 'node:fs/promises'
import path from 'node:path'
import { createHash } from 'node:crypto'
import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import './generate.mjs'

const repo = path.resolve(import.meta.dirname, '..')
const out = path.join(repo, 'artifacts/input-desktop')
const browserPath = process.env.SHADCN_CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe'
await fs.mkdir(out, { recursive: true })
const server = await createServer({
  root: import.meta.dirname,
  configFile: path.join(import.meta.dirname, 'vite.config.mjs'),
  cacheDir: path.join(out, '.vite'),
  server: { port: 4267, strictPort: true },
  optimizeDeps: {
    include: ['@base-ui/react/button', '@base-ui/react/input', 'class-variance-authority'],
    entries: [path.join(import.meta.dirname, 'input-desktop.html')],
  },
})

function measure(input) {
  const form = input.form
  const rect = element => {
    const { x, y, width, height } = element.getBoundingClientRect()
    return [x, y, width, height]
  }
  const style = getComputedStyle(input)
  const button = getComputedStyle(input, '::file-selector-button')
  return {
    files: [...input.files].map(file => file.name),
    entries: [...new FormData(form)].map(([name, value]) => [name, value.name]),
    missing: input.validity.valueMissing,
    focus: document.activeElement === document.body
      ? null
      : document.activeElement.dataset.testid ?? document.activeElement.textContent,
    changes: Number(form.dataset.changes),
    submits: Number(form.dataset.submits),
    bounds: rect(input),
    disabled_bounds: rect(form.querySelector('[data-testid=disabled]')),
    style: {
      font: style.fontSize,
      radius: style.borderRadius,
      padding: [style.paddingLeft, style.paddingTop],
      color: style.color,
      button: [button.height, button.fontSize, button.fontWeight, button.marginInlineEnd],
    },
  }
}

let browser
try {
  await server.listen()
  browser = await chromium.launch({ executablePath: browserPath, headless: true })
  const page = await browser.newPage({ viewport: { width: 600, height: 240 } })
  const cdp = await page.context().newCDPSession(page)
  await cdp.send('Accessibility.enable')
  const errors = []
  page.on('pageerror', error => errors.push(error))
  const reports = []
  const pictures = ['Lighthouse.png', '雨.jpg'].map(name => ({
    name, mimeType: name.endsWith('.jpg') ? 'image/jpeg' : 'image/png', buffer: Buffer.from('fixture'),
  }))
  for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark']) {
    for (const multiple of [false, true]) {
      const required = !multiple
      await page.goto(`http://127.0.0.1:4267/input-desktop.html?style=${style}&mode=${mode}&multiple=${multiple}&required=${required}`)
      const input = page.getByTestId('picture')
      await input.waitFor()
      await page.evaluate(() => document.fonts.ready)
      const { root } = await cdp.send('DOM.getDocument')
      const { nodeId } = await cdp.send('DOM.querySelector', { nodeId: root.nodeId, selector: '#picture' })
      const states = []
      const record = async name => {
        const state = await input.evaluate(measure)
        const { nodes: [node] } = await cdp.send('Accessibility.getPartialAXTree', { nodeId })
        const focused = node.properties?.find(prop => prop.name === 'focused')?.value.value ?? false
        states.push({
          name, ...state,
          accessible: { name: node.name.value, role: node.role.value, value: node.value?.value ?? null, focused },
        })
      }
      await record('empty')
      await page.screenshot({ path: path.join(out, `browser-file-input-${style}-${mode}-${multiple}-empty.png`) })
      if (required) {
        await page.getByRole('button', { name: 'Submit' }).click()
        await record('invalid-submit')
      }
      const [chooser] = await Promise.all([
        page.waitForEvent('filechooser'),
        multiple ? page.getByText('Picture', { exact: true }).click() : input.press('Space'),
      ])
      if (chooser.isMultiple() !== multiple) throw new Error('Unexpected file dialog multiplicity')
      await chooser.setFiles(multiple ? pictures : pictures.slice(0, 1))
      await record('selected')
      await page.screenshot({ path: path.join(out, `browser-file-input-${style}-${mode}-${multiple}-selected.png`) })
      await input.press('Tab')
      await record('tab')
      await page.getByRole('button', { name: 'Submit' }).click()
      await record('submit')
      await page.getByRole('button', { name: 'Reset' }).click()
      await record('reset')
      reports.push({ style, mode, multiple, required, states })
    }
  }
  const sourceFiles = [
    'reference/input-desktop.html', 'reference/input-desktop.tsx', 'reference/capture-input-desktop.mjs',
    'upstream/base/input.tsx', 'upstream/styles/nova.css', 'upstream/styles/vega.css',
    'reference/node_modules/@base-ui/react/input/Input.mjs',
  ]
  if (errors.length) throw new AggregateError(errors, 'The official Input fixture reported errors')
  const sources = Object.fromEntries(await Promise.all(sourceFiles.map(async name => [name,
    createHash('sha256').update(await fs.readFile(path.join(repo, name))).digest('hex'),
  ])))
  await fs.writeFile(path.join(out, 'browser.json'), JSON.stringify({ chromium: browser.version(), sources, reports }, null, 2) + '\n')
  console.log(`${reports.length} file input profiles recorded`)
} finally {
  await browser?.close()
  await server.close()
}
