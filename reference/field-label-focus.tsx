import React, { useLayoutEffect, useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Field } from "@base-ui/react/field"
import { Checkbox } from "./generated/components/checkbox"
import { FieldLabel } from "./generated/components/field"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const profile = new URLSearchParams(location.search)
installDocumentTheme(profile.get("style") ?? "nova", profile.get("mode") ?? "light")

const at = (left: number, top: number, width: number) =>
  ({ position: "absolute", left, top, width } as const)

type Patch = { native?: boolean, disabled?: boolean, nested?: boolean }
declare global {
  interface Window {
    patchFieldLabelFocus: (patch: Patch) => void
    fieldNestedClicks: () => number
  }
}

// The pinned visual Label uses a fixed <label> host. The Base render callback accepts a
// non-label host, so give that host the same visual classes and slot for the paint comparison.
const focusLabel = <span data-slot="field-label"
  className="cn-label cn-field-label group/field-label peer/field-label flex w-fit items-center select-none" />

function App() {
  const directButton = profile.get("targetKind") === "button"
  const [state, setState] = useState({ native: false, disabled: false, nested: false })
  const [clicks, setClicks] = useState(0)
  useLayoutEffect(() => { window.fieldNestedClicks = () => clicks }, [clicks])
  useLayoutEffect(() => {
    window.patchFieldLabelFocus = patch => flushSync(() => setState(current => ({ ...current, ...patch })))
  }, [])
  return <main style={{ position: "absolute", inset: 0, background: "var(--background)" }}>
    <Field.Root style={{ ...at(20, 24, 250), height: 38 }}>
      <Checkbox data-testid="target" aria-label="Target fallback" disabled={state.disabled}
        nativeButton={directButton} render={directButton ? <button type="button" /> : undefined}
        style={{ ...at(0, 0, 16), transition: "none" }} />
      <Field.Label data-testid="label" style={at(25, 0, 148)} nativeLabel={state.native}
        render={state.native ? <FieldLabel /> : focusLabel}>
        {state.nested ? <>
          <span data-testid="caption">Delivery notices</span>
          <button type="button" data-testid="nested" onClick={() => setClicks(n => n + 1)}>Options</button>
        </> : "Delivery notices"}
      </Field.Label>
    </Field.Root>
    <Checkbox data-testid="other" aria-label="Other option"
      style={{ ...at(20, 82, 16), transition: "none" }} />
    <Field.Root style={at(45, 78, 170)}>
      <Field.Label data-testid="orphan" nativeLabel={false} render={focusLabel}>
        Unassigned label
      </Field.Label>
    </Field.Root>
  </main>
}

createRoot(document.getElementById("root")!).render(<App />)