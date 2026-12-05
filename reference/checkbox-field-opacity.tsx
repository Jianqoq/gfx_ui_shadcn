import React, { useState } from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Checkbox } from "./generated/components/checkbox"
import { Field, FieldLegend, FieldSet } from "./generated/components/field"
import { Input } from "./generated/components/input"
import { Switch } from "./generated/components/switch"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") === "vega" ? "vega" : "nova",
  query.get("mode") === "dark" ? "dark" : "light")
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)

function Scene() {
  const [phase, setPhase] = useState(0)
  return <main style={{ position: "relative", width: "100vw", height: "100vh", background: "var(--background)" }}>
    <Checkbox data-testid="standalone" aria-label="Standalone" defaultChecked disabled style={at(20, 15)} />
    <Field orientation="horizontal" data-disabled="true" style={{ ...at(16, 48), width: 288, height: 36 }}>
      <Checkbox data-testid="field-a" aria-label="Field A" defaultChecked style={at(4, 7)} />
      <Checkbox data-testid="field-b" aria-label="Field B" defaultChecked disabled={phase === 1} style={at(44, 7)} />
      <Switch aria-label="Field switch" defaultChecked disabled={phase === 2} style={at(85, 7)} />
      <Button disabled={phase === 3} style={at(131, 0)}>Action</Button>
      <Input aria-label="Field input" disabled={phase === 4} style={{ ...at(213, 0), width: 69 }} />
    </Field>
    <FieldSet disabled={phase === 5} style={{ ...at(20, 101), width: 200 }}>
      <FieldLegend>
        <Field orientation="horizontal">
          <Checkbox data-testid="legend" aria-label="Legend" defaultChecked />
        </Field>
      </FieldLegend>
      <Field orientation="horizontal">
        <Checkbox data-testid="body" aria-label="Body" defaultChecked />
      </Field>
    </FieldSet>
    <Button data-testid="next" style={at(234, 142)} onClick={() => setPhase(n => n + 1)}>Next</Button>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)