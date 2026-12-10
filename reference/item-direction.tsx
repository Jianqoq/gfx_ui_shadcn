import { createRoot } from 'react-dom/client'
import { Items } from './items'
import { installDocumentTheme } from './document-theme'
import './generated/reference.css'

const query = new URLSearchParams(location.search)
const style = query.get('style') ?? 'nova'
installDocumentTheme(style, query.get('mode') ?? 'light')
createRoot(document.getElementById('root')!).render(<Items style={style} theme={() => ({})} />)
