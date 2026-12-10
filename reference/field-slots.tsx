import { type CSSProperties, useLayoutEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import {
  Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel,
  FieldLegend, FieldSeparator, FieldSet, FieldTitle,
} from "./generated/components/field"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const style = query.get("style") === "vega" ? "vega" : "nova"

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

function LinkScene() {
  const mode = query.get("mode") === "dark" ? "dark" : "light"
  const palette = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
  const colors = Object.fromEntries(Object.entries(palette).map(([key, value]) => [`--${key}`, value]))
  const [activations, setActivations] = useState({ href: "", count: 0 })
  const link = (id: string) => (
    <a
      data-testid={`link-${id}`}
      href={`#${id}`}
      onClick={event => {
        event.preventDefault()
        setActivations(current => ({ href: `#${id}`, count: current.count + 1 }))
      }}
    >View details</a>
  )
  return (
    <main
      data-testid="description-links"
      className={`style-${style}${mode === "dark" ? " dark" : ""}`}
      style={{ ...colors, "--primary": "rgb(37, 99, 235)", position: "relative",
        width: 560, height: 300, background: "var(--background)", color: "var(--foreground)" } as CSSProperties}
    >
      <FieldDescription style={{ position: "absolute", left: 24, top: 80 }}>{link("direct")}</FieldDescription>
      <FieldDescription style={{ position: "absolute", left: 24, top: 164 }}><span>{link("nested")}</span></FieldDescription>
      <output data-testid="link-status" style={{ position: "absolute", left: 24, top: 242 }}>
        {activations.count ? `${activations.href} · ${activations.count}` : "Ready"}
      </output>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(query.get("scene") === "links" ? <LinkScene /> : <Scene />)
