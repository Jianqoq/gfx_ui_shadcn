import React, { useLayoutEffect, useRef, useState } from "react"
import { CheckboxGroup } from "@base-ui/react/checkbox-group"
import { Field as BaseField } from "@base-ui/react/field"
import { Form } from "@base-ui/react/form"
import { createRoot } from "react-dom/client"
import { flushSync } from "react-dom"
import { Button } from "./generated/components/button"
import { Checkbox } from "./generated/components/checkbox"
import { Field, FieldError } from "./generated/components/field"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const search = new URLSearchParams(location.search)
installDocumentTheme(search.get("style") ?? "nova", search.get("mode") ?? "light")
const validationMode = (search.get("validation") ?? "onSubmit") as "onSubmit" | "onBlur" | "onChange"
const all = ["a", "b", "c"]
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)

type Options = { blocked: boolean, disabled: boolean, errors?: Record<string, string[]> }
type Report = { validation: unknown[][], submits: unknown[] }
declare global {
  interface Window {
    patchValidation: (patch: Partial<Options>) => void
    validateCheckboxField: () => void
    checkboxValidationReport: () => Report
  }
}

function App() {
  const [options, setOptions] = useState<Options>({ blocked: false, disabled: false })
  const [values, setValues] = useState<string[]>([])
  const events = useRef<unknown[][]>([])
  const submits = useRef<unknown[]>([])
  const actions = useRef<{ validate(): void }>(null)
  useLayoutEffect(() => {
    window.patchValidation = patch => flushSync(() => setOptions(old => ({ ...old, ...patch })))
    window.validateCheckboxField = () => flushSync(() => actions.current!.validate())
    window.checkboxValidationReport = () => ({
      validation: events.current.splice(0), submits: submits.current.splice(0),
    })
  }, [])
  function item(id: string, left: number, parent = false) {
    return <Checkbox key={id} data-testid={id} aria-label={id} name="ignored-name" value={id}
      parent={parent} required={!parent} disabled={id === "c"}
      style={{ ...at(left, 0), transition: "none" }} />
  }
  return <Form data-testid="form" errors={options.errors} validationMode={validationMode}
    style={{ ...at(0, 0), inset: 0, background: "var(--background)" }}
    onFormSubmit={data => submits.current.push(data)}>
    <BaseField.Root data-testid="field-root" name="alerts" disabled={options.disabled}
      actionsRef={actions} style={{ ...at(20, 16), width: 264, height: 100 }}
      validate={(next, formValues) => {
        const selection = next as string[]
        events.current.push([selection.slice(), formValues])
        if (options.blocked) return ["Review alert settings", "Confirm this delivery channel"]
        return selection.includes("a") && selection.includes("b") ? null : "Select both alerts"
      }}>
      <Field style={{ ...at(0, 0), width: 264, height: 100 }}>
        <CheckboxGroup data-testid="group" value={values} allValues={all} onValueChange={setValues}
          style={{ ...at(8, 4), width: 160, height: 16 }}>
          {item("parent", 0, true)}
          {all.map((id, index) => item(id, (index + 1) * 36))}
        </CheckboxGroup>
        <BaseField.Error data-testid="error" style={{ ...at(8, 36), transition: "none" }}
          render={props => <FieldError {...props} />} />
      </Field>
    </BaseField.Root>
    <Button type="submit" data-testid="submit" style={at(28, 118)}>Submit</Button>
    <Button type="button" data-testid="outside" style={at(100, 118)}>Outside</Button>
  </Form>
}
createRoot(document.getElementById("root")!).render(<App />)