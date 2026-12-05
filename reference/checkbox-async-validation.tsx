import React, { useLayoutEffect, useRef, useState } from "react"
import { CheckboxGroup } from "@base-ui/react/checkbox-group"
import { Field } from "@base-ui/react/field"
import { Form } from "@base-ui/react/form"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Checkbox } from "./generated/components/checkbox"
import { FieldError } from "./generated/components/field"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const search = new URLSearchParams(location.search)
installDocumentTheme(search.get("style") ?? "nova", search.get("mode") ?? "light")
const DEBOUNCE_MS = 900
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)

declare global {
  interface Window {
    asyncCheckboxReport: () => { calls: string[][]; submissions: unknown[] }
    resolveCheckboxValidation: (id: number, error: string | null) => void
  }
}

function Scene() {
  const [values, setValues] = useState<string[]>([])
  const calls = useRef<string[][]>([])
  const submissions = useRef<unknown[]>([])
  const pending = useRef(new Map<number, (error: string | null) => void>())
  useLayoutEffect(() => {
    window.asyncCheckboxReport = () => ({ calls: calls.current.slice(), submissions: submissions.current.slice() })
    window.resolveCheckboxValidation = (id, error) => {
      const resolve = pending.current.get(id)
      if (!resolve) throw new Error("Unknown validation request " + id)
      pending.current.delete(id)
      resolve(error)
    }
  }, [])
  return <Form data-testid="form" validationMode="onChange"
    style={{ ...at(0, 0), inset: 0, background: "var(--background)" }}
    onFormSubmit={values => submissions.current.push(values)}>
    <Field.Root name="alerts" data-testid="field" validationDebounceTime={DEBOUNCE_MS}
      style={{ ...at(20, 16), width: 230, height: 74 }}
      validate={(value, others) => {
        if ((value as string[]).join("|") !== (others.alerts as string[]).join("|")) {
          throw new Error("logical selection differs from named Form value")
        }
        const id = calls.current.push((value as string[]).slice())
        return new Promise<string | null>(resolve => pending.current.set(id, resolve))
      }}>
      <CheckboxGroup value={values} onValueChange={setValues}>
        <Checkbox data-testid="a" aria-label="A" value="a" required style={{ ...at(8, 4), transition: "none" }} />
        <Checkbox data-testid="b" aria-label="B" value="b" style={{ ...at(44, 4), transition: "none" }} />
      </CheckboxGroup>
      <Field.Error render={props => <FieldError {...props} />} data-testid="error"
        style={{ ...at(8, 33), transition: "none" }} />
    </Field.Root>
    <Button type="submit" data-testid="submit" style={at(28, 86)}>Submit</Button>
  </Form>
}

createRoot(document.getElementById("root")!).render(<Scene />)