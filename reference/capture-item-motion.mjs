import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { createHash } from 'node:crypto'
import fs from 'node:fs/promises'
import path from 'node:path'
import { promisify } from 'node:util'
import { chromium } from 'playwright-core'
import { createServer } from 'vite'
import './generate.mjs'

const reference = import.meta.dirname
const repo = path.dirname(reference)
const output = path.join(repo, 'artifacts/item-motion')
const exe = process.argv[2] && path.resolve(process.argv[2])
const run = promisify(execFile)
const times = [0, 50, 100]
const clip = { x: 28, y: 28, width: 232, height: 64 }
const port = 4269
const server = await createServer({
  root: reference, configFile: path.join(reference, 'vite.config.mjs'),
  cacheDir: path.join(output, '.vite'),
  optimizeDeps: {
    include: ['@base-ui/react/use-render', '@base-ui/react/merge-props', 'class-variance-authority'],
    entries: ['item-motion.html'],
  },
  server: { port, strictPort: true },
})

async function hash(filename) {
  return createHash('sha256').update(await fs.readFile(path.resolve(repo, filename))).digest('hex')
}

async function capture(browser, style, mode, directory) {
  const page = await browser.newPage({ viewport: { width: 320, height: 144 }, deviceScaleFactor: 1 })
  const errors = []
  page.on('pageerror', error => errors.push(error))
  await page.goto(`http://127.0.0.1:${port}/item-motion.html?style=${style}&mode=${mode}`)
  const subject = page.getByTestId('subject')
  await subject.waitFor()
  const accessible = await subject.ariaSnapshot()
  assert.match(accessible, /link "Release notes"/)
  await page.evaluate(() => document.fonts.ready)
  await page.screenshot({ path: path.join(directory, 'browser-initial.png'), clip })
  const phases = []
  for (const phase of ['hover', 'leave', 'focus', 'blur']) {
    if (phase === 'hover') await page.mouse.move(226, 50)
    else if (phase === 'leave') await page.mouse.move(300, 130)
    else await page.keyboard.press('Tab')
    const transitions = await subject.evaluate(node => {
      getComputedStyle(node).backgroundColor
      window.itemTracks = node.getAnimations()
      return window.itemTracks.map(track => {
        track.pause()
        const { duration, easing } = track.effect.getTiming()
        return { property: track.transitionProperty, duration, easing }
      }).sort((a, b) => a.property.localeCompare(b.property))
    })
    const color = phase === 'hover' || phase === 'leave'
    const settled = color ? ['background-color'] : [
      'border-bottom-color', 'border-left-color', 'border-right-color', 'border-top-color',
    ]
    assert.deepEqual(transitions.map(track => track.property), settled)
    assert.ok(transitions.every(track => track.duration === 100 && track.easing === 'cubic-bezier(0.4, 0, 0.2, 1)'))
    const frames = []
    for (const ms of times) {
      frames.push(await subject.evaluate((node, ms) => {
        for (const track of window.itemTracks) track.currentTime = ms
        const css = getComputedStyle(node)
        return { ms, fill: css.backgroundColor, border: css.borderTopColor,
          ring: css.boxShadow, focused: node.matches(':focus-visible') }
      }, ms))
      await page.screenshot({ path: path.join(directory, `browser-${phase}-${ms}.png`), clip })
    }
    await subject.evaluate(() => { for (const track of window.itemTracks) track.finish() })
    assert.ok(frames.every(frame => frame.focused === (phase === 'focus')))
    assert.equal(new Set(frames.map(frame => frame.ring)).size, 1)
    phases.push({ phase, transitions, frames })
  }
  if (errors.length) throw new AggregateError(errors)
  await page.close()
  return { accessible, phases }
}

let browser
try {
  await fs.mkdir(output, { recursive: true })
  await server.listen()
  browser = await chromium.launch({
    executablePath: process.env.SHADCN_CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe',
  })
  const executable = exe && await hash(exe)
  const reports = []
  for (const style of ['nova', 'vega']) for (const mode of ['light', 'dark']) {
    const directory = path.join(output, `${style}-${mode}`)
    await fs.mkdir(directory, { recursive: true })
    reports.push({ style, mode, ...await capture(browser, style, mode, directory) })
    if (exe) {
      await run(exe, [], {
        cwd: repo, timeout: 50000, windowsHide: true,
        env: { ...process.env, SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_ITEM_MOTION: directory },
      })
    }
  }
  if (exe) assert.equal(await hash(exe), executable)
  const sources = Object.fromEntries(await Promise.all([
    'reference/item-motion.html', 'reference/item-motion.tsx', 'reference/capture-item-motion.mjs',
    'reference/document-theme.ts', 'upstream/base/item.tsx', 'upstream/styles/nova.css',
    'upstream/styles/vega.css', 'upstream/themes.ts',
  ].map(async name => [name, await hash(name)])))
  await fs.writeFile(path.join(output, 'browser.json'), JSON.stringify({
    chromium: browser.version(), executable: executable ?? null, reports, sources,
  }, null, 2) + '\n')
  console.log(`Item motion captured in ${reports.length} themes`)
} finally {
  await browser?.close()
  await server.close()
}
