import React, { useLayoutEffect, useRef, useState } from "react"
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
const mode = (search.get("validation") ?? "onSubmit") as "onSubmit" | "onBlur" | "onChange"
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)

type Options = {
  blocked: boolean
  disabled: boolean
  readonly: boolean
  errors?: Record<string, string[]>
}
type Report = { validation: unknown[][], submits: unknown[] }
declare global {
  interface Window {
    patchValidation: (patch: Partial<Options>) => void
    validateCheckboxField: () => void
    checkboxValidationReport: () => Report
  }
}

function App() {
  const [options, setOptions] = useState<Options>({ blocked: false, disabled: false, readonly: false })
  const calls = useRef<unknown[][]>([])
  const submits = useRef<unknown[]>([])
  const actions = useRef<{ validate(): void }>(null)
  useLayoutEffect(() => {
    window.patchValidation = patch => flushSync(() => setOptions(old => ({ ...old, ...patch })))
    window.validateCheckboxField = () => flushSync(() => actions.current!.validate())
    window.checkboxValidationReport = () => ({
      validation: calls.current.splice(0), submits: submits.current.splice(0),
    })
  }, [])
  return <Form data-testid="form" errors={options.errors} validationMode={mode}
    style={{ ...at(0, 0), inset: 0, background: "var(--background)" }}
    onFormSubmit={value => submits.current.push(value)}>
    <BaseField.Root data-testid="field-root" name="alerts" disabled={options.disabled}
      actionsRef={actions} style={{ ...at(20, 16), width: 264, height: 100 }}
      validate={(value, formValues) => {
        calls.current.push([value, formValues])
        return options.blocked ? ["Review the agreement", "Confirm your selection"] : null
      }}>
      <Field orientation="horizontal" style={{ ...at(0, 0), width: 264, height: 100 }}>
        <Checkbox data-testid="agreement" aria-label="Agreement" name="ignored-name"
          value="yes" uncheckedValue="off" required readOnly={options.readonly}
          style={{ ...at(8, 4), transition: "none" }} />
        <BaseField.Error data-testid="error" style={{ ...at(8, 36), transition: "none" }}
          render={props => <FieldError {...props} />} />
      </Field>
    </BaseField.Root>
    <Button type="submit" data-testid="submit" style={at(28, 118)}>Submit</Button>
    <Button type="button" data-testid="outside" style={at(100, 118)}>Outside</Button>
  </Form>
}
createRoot(document.getElementById("root")!).render(<App />)