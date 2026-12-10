import { useState } from 'react'
import { createRoot } from 'react-dom/client'
import { Button } from './generated/components/button'
import { Checkbox } from './generated/components/checkbox'
import { FieldLegend, FieldSet } from './generated/components/field'
import { Label } from './generated/components/label'
import { Switch } from './generated/components/switch'
import { installDocumentTheme } from './document-theme'
import './generated/reference.css'

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get('style') || 'nova', query.get('mode') || 'light')
document.body.style.background = 'var(--background)'

const changes: Record<string, number> = {}
Object.assign(window, { checkableLabelChanges: changes })

function row(id: string, name: string, type: 'checkbox' | 'switch', wrapped = false, native = false) {
  const Component = type === 'checkbox' ? Checkbox : Switch
  const control = <Component id={id} data-testid={id}
    nativeButton={native} render={native ? <button /> : undefined}
    onCheckedChange={() => { changes[id] = (changes[id] || 0) + 1 }} />
  const caption = <span data-testid={`${id}-caption`}>{name}</span>
  return <div style={{ display: 'flex', alignItems: 'center', gap: 8, height: 32 }}>
    {wrapped
      ? <Label data-testid={`${id}-label`}>{caption}{control}</Label>
      : <><Label data-testid={`${id}-label`} htmlFor={id}>{caption}</Label>{control}</>}
  </div>
}

function Scene() {
  const [disabled, setDisabled] = useState(false)
  return <main style={{ width: 440, padding: 24, display: 'flex', flexDirection: 'column', gap: 12 }}>
    <Button data-testid="toggle" style={{ alignSelf: 'flex-start' }} onClick={() => setDisabled(value => !value)}>
      Toggle fieldset
    </Button>
    <FieldSet data-testid="fieldset" disabled={disabled}>
      <FieldLegend>
        <span>Legend controls</span>
        {row('legend-checkbox', 'Legend checkbox', 'checkbox', true)}
        {row('legend-switch', 'Legend switch', 'switch')}
      </FieldLegend>
      {row('checkbox', 'Checkbox', 'checkbox', true)}
      {row('switch', 'Switch', 'switch')}
      {row('native-checkbox', 'Button checkbox', 'checkbox', false, true)}
      {row('native-switch', 'Button switch', 'switch', false, true)}
    </FieldSet>
  </main>
}

createRoot(document.getElementById('root')!).render(<Scene />)
