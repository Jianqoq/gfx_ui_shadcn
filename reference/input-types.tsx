import * as React from 'react'
import { createRoot } from 'react-dom/client'
import { Input } from './generated/components/input'
import './generated/reference.css'

const query = new URLSearchParams(location.search)

function Scene() {
  const [value, setValue] = React.useState('')
  const [changes, setChanges] = React.useState(0)
  React.useLayoutEffect(() => {
    (window as Window & { setInput?: (value: string) => void }).setInput = setValue
  }, [])
  return <form data-changes={changes}>
    <Input type={query.get('type') ?? 'text'} multiple={query.has('multiple')}
      required={query.has('required')} readOnly={query.has('readonly')} disabled={query.has('disabled')}
      value={value} onChange={event => {
        setValue(event.target.value)
        setChanges(count => count + 1)
      }}
      aria-label="Input" name="input" />
  </form>
}

createRoot(document.getElementById('root')!).render(<Scene />)
