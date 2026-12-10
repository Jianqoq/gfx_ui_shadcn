import { useState } from 'react'
import { createRoot } from 'react-dom/client'
import { MarkerContent } from './generated/components/marker'
import { installDocumentTheme } from './document-theme'
import './generated/reference.css'

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get('style') || 'nova', query.get('mode') || 'light')
document.body.style.background = 'var(--background)'

const linkStyle = {
  display: 'inline-flex',
  height: 20,
  alignItems: 'center',
  whiteSpace: 'nowrap',
} as const

function Scene() {
  const [count, setCount] = useState(0)
  return (
    <main style={{ padding: 24, display: 'flex', flexDirection: 'column', alignItems: 'flex-start',
      gap: 16, color: 'var(--muted-foreground)' }}>
      <MarkerContent style={{ display: 'block' }}>
        <a data-testid="direct" style={linkStyle} href="#details" onClick={event => {
          event.preventDefault()
          setCount(value => value + 1)
        }}>Direct link</a>
      </MarkerContent>
      <MarkerContent style={{ display: 'block' }}>
        <span style={{ display: 'block' }}>
          <a data-testid="nested" style={linkStyle} href="#nested" onClick={event => {
            event.preventDefault()
            setCount(value => value + 1)
          }}>Nested link</a>
        </span>
      </MarkerContent>
      <MarkerContent style={{ display: 'block' }}>
        <span data-testid="role" style={linkStyle} role="link" tabIndex={0}>Role link</span>
      </MarkerContent>
      <output data-testid="count">{count}</output>
    </main>
  )
}

createRoot(document.getElementById('root')!).render(<Scene />)
