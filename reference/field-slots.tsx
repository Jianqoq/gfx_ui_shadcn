import { useLayoutEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import {
  Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel,
  FieldLegend, FieldSeparator, FieldSet, FieldTitle,
} from "./generated/components/field"
import "./generated/reference.css"

function Scene() {
  const [phase, setPhase] = useState(0)
  useLayoutEffect(() => {
    Object.assign(window, { setFieldSlotPhase: setPhase })
  }, [])
  const active = phase === 1
  const orientation = active ? "horizontal" : phase === 2 ? "responsive" : "vertical"
  return (
    <main className="style-nova" data-phase={phase} style={{ width: 320 }}>
      <FieldSet data-testid="fieldset">
        {phase > 0 && <FieldLegend data-testid="legend" variant={active ? "label" : "legend"}>Access</FieldLegend>}
        <FieldGroup data-testid="group">
          <Field data-testid="field" orientation={orientation} data-disabled={active || undefined} data-invalid={active || undefined}>
            <FieldLabel data-testid="label">Email</FieldLabel>
            <FieldTitle data-testid="title">Contact</FieldTitle>
            <FieldContent data-testid="content">
              <FieldDescription data-testid="description">Account updates</FieldDescription>
            </FieldContent>
          </Field>
          <FieldSeparator data-testid="separator">{active ? "Or" : null}</FieldSeparator>
          <Field>
            <div data-testid="before" style={{ height: 12 }} />
            <FieldError data-testid="error" errors={active ? [{ message: "Required" }] : []} />
            <div data-testid="after" style={{ height: 12 }} />
          </Field>
        </FieldGroup>
      </FieldSet>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
