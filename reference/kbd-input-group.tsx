import { useState } from 'react'
import { createRoot } from 'react-dom/client'
import { Button } from './generated/components/button'
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from './generated/components/input-group'
import { Kbd, KbdGroup } from './generated/components/kbd'
import { installDocumentTheme } from './document-theme'
import './generated/reference.css'

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get('style') || 'nova', query.get('mode') || 'light')
document.body.style.background = 'var(--background)'
const cases = ['direct', 'nested', 'group', 'slot-only', 'mixed']

function Scene() {
  const [changed, setChanged] = useState(false)
  document.documentElement.style.setProperty('--radius', changed ? '0.75rem' : '0.625rem')
  return (
    <main style={{ padding: 24, display: 'flex', flexDirection: 'column', alignItems: 'flex-start', gap: 12 }}>
      <Button data-testid="toggle" style={{ width: 144, height: 32 }} onClick={() => setChanged(v => !v)}>
        Change radius
      </Button>
      {cases.map(name => {
        const key = <Kbd data-testid="key" data-slot={changed ? 'app-key' : 'kbd'}>K</Kbd>
        return (
          <InputGroup key={name} data-testid={name} style={{ width: 280 }}>
            <InputGroupInput data-testid="input" aria-label={name} placeholder="Search" />
            <InputGroupAddon data-testid="addon" align="inline-end" data-slot={changed ? 'app-addon' : 'input-group-addon'}>
              {name === 'direct' && key}
              {name === 'nested' && <span style={{ display: 'flex' }}>{key}</span>}
              {name === 'group' && <KbdGroup data-testid="hint-group" style={{ background: 'var(--accent)' }}>{key}</KbdGroup>}
              {name === 'slot-only' && <span data-slot="kbd" data-testid="placeholder" style={{ width: 20, height: 20 }} />}
              {name === 'mixed' && <><InputGroupButton data-testid="action" size="xs">Run</InputGroupButton>{key}</>}
            </InputGroupAddon>
          </InputGroup>
        )
      })}
    </main>
  )
}

createRoot(document.getElementById('root')!).render(<Scene />)
