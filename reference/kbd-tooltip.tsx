import { useState } from 'react'
import { createRoot } from 'react-dom/client'
import { Kbd, KbdGroup } from './generated/components/kbd'
import { Tooltip, TooltipContent, TooltipTrigger } from './generated/components/tooltip'
import { installDocumentTheme } from './document-theme'
import './generated/reference.css'

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get('style') || 'nova', query.get('mode') || 'light')
document.body.style.background = 'var(--background)'

function Scene() {
  const [marked, setMarked] = useState(true)
  return (
    <main>
      <button data-testid="toggle" onClick={() => setMarked(value => !value)}
        style={{ position: 'absolute', left: 16, top: 16, width: 100, height: 32 }}>
        Toggle slot
      </button>
      <Tooltip open>
        <TooltipTrigger style={{ position: 'absolute', left: 140, top: 120, width: 64, height: 32 }}>
          Trigger
        </TooltipTrigger>
        <TooltipContent data-testid="popup">
          <span data-testid="lead">Save</span>
          <KbdGroup data-testid="group">
            <Kbd data-testid="key" data-slot={marked ? 'kbd' : undefined}>K</Kbd>
          </KbdGroup>
        </TooltipContent>
      </Tooltip>
    </main>
  )
}

createRoot(document.getElementById('root')!).render(<Scene />)
