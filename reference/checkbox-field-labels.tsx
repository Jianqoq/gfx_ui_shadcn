import React, { useLayoutEffect, useState } from "react"
import { CheckboxGroup } from "@base-ui/react/checkbox-group"
import { Field } from "@base-ui/react/field"
import { createRoot } from "react-dom/client"
import { flushSync } from "react-dom"
import { Checkbox } from "./generated/components/checkbox"
import { FieldDescription, FieldLabel } from "./generated/components/field"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")

const at = (left: number, top: number, width: number) =>
  ({ position: "absolute", left, top, width } as const)

type Patch = { label?: boolean, hint?: boolean, disabled?: boolean }
declare global {
  interface Window {
    patchCheckboxLabels: (patch: Patch) => void
    readCheckboxLabels: () => string[]
  }
}

function App() {
  const [parts, setParts] = useState({ label: true, hint: true, disabled: false })
  const [values, setValues] = useState<string[]>([])
  useLayoutEffect(() => {
    window.patchCheckboxLabels = patch => flushSync(() => setParts(old => ({ ...old, ...patch })))
    window.readCheckboxLabels = () => values
  }, [values])
  return <main style={{ position: "absolute", inset: 0, background: "var(--background)" }}>
    <Field.Root style={{ ...at(20, 20, 330), height: 168 }}>
      <Field.Label data-testid="group-label" style={at(0, 0, 155)} render={<FieldLabel />}>
        Delivery options
      </Field.Label>
      <Field.Description id="shared" data-testid="shared" style={at(0, 24, 320)} render={<FieldDescription />}>
        Shared delivery information
      </Field.Description>
      <CheckboxGroup value={values} allValues={["a", "b"]} onValueChange={setValues}
        data-testid="group" aria-label="Delivery fallback" style={{ ...at(0, 62, 330), height: 66 }}>
        <Field.Item disabled={parts.disabled} style={{ ...at(0, 0, 155), height: 60 }}>
          <Checkbox name="delivery" value="a" data-testid="a" aria-label="First fallback"
            style={{ ...at(0, 0, 16), transition: "none" }} />
          {parts.label && <Field.Label data-testid="label-a" style={at(24, 0, 125)}
            render={<FieldLabel />}>First channel</Field.Label>}
          {parts.hint && <Field.Description data-testid="hint-a" style={at(24, 24, 125)}
            render={<FieldDescription />}>First hint</Field.Description>}
        </Field.Item>
        <Field.Item style={{ ...at(160, 0, 155), height: 60 }}>
          <Checkbox name="delivery" value="b" data-testid="b" aria-label="Second fallback"
            aria-labelledby="authored" aria-describedby="authored shared" style={{ ...at(0, 0, 16), transition: "none" }} />
          <Field.Label data-testid="label-b" style={at(24, 0, 125)} render={<FieldLabel />}>
            Second channel
          </Field.Label>
          <Field.Description data-testid="hint-b" style={at(24, 24, 125)} render={<FieldDescription />}>
            Second hint
          </Field.Description>
        </Field.Item>
      </CheckboxGroup>
      <FieldLabel id="authored" data-testid="authored" style={at(0, 133, 160)}>
        Authored reference
      </FieldLabel>
      <Field.Root style={{ ...at(168, 123, 155), height: 48 }}>
        <Checkbox data-testid="solo" aria-label="Solo fallback"
          style={{ ...at(0, 0, 16), transition: "none" }} />
        <Field.Label data-testid="label-solo" style={at(24, 0, 125)} render={<FieldLabel />}>
          Standalone
        </Field.Label>
        <Field.Description data-testid="hint-solo" style={at(24, 24, 125)} render={<FieldDescription />}>
          Standalone hint
        </Field.Description>
      </Field.Root>
    </Field.Root>
  </main>
}
createRoot(document.getElementById("root")!).render(<App />)