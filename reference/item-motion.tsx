import { createRoot } from 'react-dom/client'
import { Item, ItemContent, ItemTitle } from './generated/components/item'
import { installDocumentTheme } from './document-theme'
import './generated/reference.css'

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get('style') ?? 'nova', query.get('mode') ?? 'light')

createRoot(document.getElementById('root')!).render(
  <main style={{ width: 320, height: 144, background: 'var(--background)', color: 'var(--foreground)' }}>
    <Item data-testid="subject" render={<a href="#notes" />} variant="outline"
      style={{ position: 'absolute', left: 32, top: 32, width: 224, height: 56 }}>
      <ItemContent><ItemTitle>Release notes</ItemTitle></ItemContent>
    </Item>
    <button aria-label="After" style={{ position: 'absolute', left: 32, top: 108 }}>After</button>
  </main>,
)
