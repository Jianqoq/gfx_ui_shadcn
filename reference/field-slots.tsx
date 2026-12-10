import { useLayoutEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import {
  Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel,
  FieldLegend, FieldSeparator, FieldSet, FieldTitle,
} from "./generated/components/field"
import "./generated/reference.css"

const style = new URLSearchParams(location.search).get("style") === "vega" ? "vega" : "nova"

function Scene() {
  const [phase, setPhase] = useState(0)
  const [spacing, setSpacing] = useState({ step: "last", legend: false, error: false, trailing: false })
  useLayoutEffect(() => {
    Object.assign(window, { setFieldSlotPhase: setPhase, setFieldDescriptionSpacing: setSpacing })
  }, [])
  const active = phase === 1
  const orientation = active ? "horizontal" : phase === 2 ? "responsive" : "vertical"
  return (
    <main className={`style-${style}`} data-phase={phase} style={{ width: 320 }}>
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
      <Field data-testid="description-spacing" data-step={spacing.step}>
        <div data-testid="preceding-part" data-variant={spacing.legend ? "legend" : undefined} style={{ height: 12 }} />
        <FieldDescription data-testid="spacing-description">Use a work email.</FieldDescription>
        <FieldError errors={spacing.error ? [{ message: "Required" }] : []} />
        {spacing.trailing && <div style={{ display: "none" }} />}
      </Field>
      <FieldSet>
        <FieldLegend data-testid="spacing-legend" variant={spacing.legend ? "legend" : "label"}>Profile</FieldLegend>
        <FieldDescription data-testid="fieldset-description">Choose your profile settings.</FieldDescription>
      </FieldSet>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
