import * as React from 'react'
import { createRoot } from 'react-dom/client'
import {
  InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput, InputGroupText,
} from './generated/components/input-group'
import { installDocumentTheme } from './document-theme'
import './generated/reference.css'

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get('style') ?? 'nova', query.get('mode') ?? 'light')

function Swatch({ name, width }: { name: string, width: number }) {
  return <span data-testid={name} style={{ width, height: 12, flexShrink: 0, background: 'currentColor' }} />
}

createRoot(document.getElementById('root')!).render(
  <main id="direction" style={{ padding: 24 }}>
    <InputGroup data-testid="group" aria-label="Search market data" style={{ width: 320 }}>
      <InputGroupInput data-testid="query" type="search" defaultValue="market" aria-label="Query" />
      <InputGroupAddon data-testid="prefix" align="inline-start">
        <InputGroupText data-testid="text">
          <Swatch name="first" width={12} />
          <Swatch name="second" width={20} />
        </InputGroupText>
      </InputGroupAddon>
      <InputGroupAddon data-testid="suffix" align="inline-end">
        <InputGroupButton data-testid="action" size="icon-xs" aria-label="Apply">
          <Swatch name="button-glyph" width={12} />
        </InputGroupButton>
      </InputGroupAddon>
    </InputGroup>
  </main>,
)
