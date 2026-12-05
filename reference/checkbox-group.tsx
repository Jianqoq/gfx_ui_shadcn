import React, { useLayoutEffect, useRef, useState } from "react"
import { CheckboxGroup } from "@base-ui/react/checkbox-group"
import { Field } from "@base-ui/react/field"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Checkbox } from "./generated/components/checkbox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const search = new URLSearchParams(location.search)
installDocumentTheme(search.get("style") ?? "nova", search.get("mode") ?? "light")
const members = ["alpha", "beta", "gamma"]
const initial = ["beta", "gamma"]
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)
type Options = {
  disabled: boolean
  itemDisabled: boolean
  cancelItem: boolean
  cancelGroup: boolean
  acceptPlain: boolean
  plainValue?: string[]
}

declare global {
  interface Window {
    patchCheckboxGroup: (patch: Partial<Options>) => void
    checkboxGroupReport: () => { values: string[][], events: unknown[] }
  }
}
function App() {
  const [options, setOptions] = useState<Options>({
    disabled: false, itemDisabled: true, cancelItem: false, cancelGroup: false, acceptPlain: false,
  })
  const [plain, setPlain] = useState(["one"])
  const whole = useRef(initial)
  const events = useRef<unknown[]>([])
  useLayoutEffect(() => {
    window.patchCheckboxGroup = patch => flushSync(() => {
      setOptions(old => ({ ...old, ...patch }))
      if (patch.plainValue) setPlain(patch.plainValue)
    })
    window.checkboxGroupReport = () => ({ values: [whole.current, plain], events: events.current.splice(0) })
  }, [plain])
  function item(id: string, left: number, name: string, parent = false) {
    return <Field.Item key={id} disabled={id === "gamma" && options.itemDisabled} style={at(left, 0)}>
      <Checkbox data-testid={id} aria-label={id} name={name} value={id}
        parent={parent} uncheckedValue={"unchecked-" + id}
        style={{ ...at(0, 0), transition: "none" }}
        onCheckedChange={(next, details) => {
          events.current.push(["checked", id, next])
          if (options.cancelItem) details.cancel()
        }} />
    </Field.Item>
  }
  return <form data-testid="form" style={{ ...at(0, 0), inset: 0, background: "var(--background)" }}>
    <Field.Root style={{ display: "contents" }}>
      <CheckboxGroup data-testid="whole" aria-label="Whole" allValues={members}
        disabled={options.disabled} defaultValue={initial} style={{ ...at(24, 30), width: 144, height: 16 }}
        onValueChange={(next, details) => {
          events.current.push(["values", "whole", next])
          if (options.cancelGroup) details.cancel()
          else whole.current = next
        }}>
        {item("parent", 0, "master", true)}
        {members.map((id, i) => item(id, (i + 1) * 36, "whole"))}
      </CheckboxGroup>
    </Field.Root>
    <Field.Root style={{ display: "contents" }}>
      <CheckboxGroup data-testid="plain" aria-label="Plain" value={plain}
        style={{ ...at(24, 76), width: 72, height: 16 }}
        onValueChange={next => {
          events.current.push(["values", "plain", next])
          if (options.acceptPlain) setPlain(next)
        }}>
        {item("one", 0, "plain")}
        {item("two", 36, "plain")}
      </CheckboxGroup>
    </Field.Root>
  </form>
}
createRoot(document.getElementById("root")!).render(<App />)
