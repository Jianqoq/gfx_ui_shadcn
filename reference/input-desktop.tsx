import * as React from 'react'
import { createRoot } from 'react-dom/client'
import { Button } from './generated/components/button'
import { Input } from './generated/components/input'
import { THEMES } from '../upstream/themes'
import './generated/reference.css'

const query = new URLSearchParams(location.search)
const style = query.get('style') ?? 'nova'
const mode = query.get('mode') ?? 'light'
const multiple = query.get('multiple') === 'true'
const vars = THEMES.find(theme => theme.name === 'neutral')!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(vars).map(([name, value]) => [`--${name}`, value]))

function Scene() {
  const [result, setResult] = React.useState({ changes: 0, submits: 0 })
  return <main className={`style-${style}${mode === 'dark' ? ' dark' : ''}`}
    style={{ ...theme, minHeight: '100vh', padding: 24, background: 'var(--background)', color: 'var(--foreground)' }}>
    <form data-testid="form" data-changes={result.changes} data-submits={result.submits}
      onSubmit={event => {
        event.preventDefault()
        setResult(previous => ({ ...previous, submits: previous.submits + 1 }))
      }} style={{ display: 'grid', gap: 12, width: 320 }}>
      <label htmlFor="picture">Picture</label>
      <Input id="picture" name="picture" data-testid="picture" type="file" accept=".png,.jpg"
        required={query.get('required') === 'true'} multiple={multiple}
        onChange={() => setResult(previous => ({ ...previous, changes: previous.changes + 1 }))} />
      <Input aria-label="Unavailable picture" type="file" data-testid="disabled" name="disabled" disabled />
      <div style={{ display: 'flex', gap: 8 }}>
        <Button type="submit" variant="outline">Submit</Button>
        <Button type="reset" variant="outline">Reset</Button>
      </div>
    </form>
  </main>
}

createRoot(document.getElementById('root')!).render(<Scene />)
