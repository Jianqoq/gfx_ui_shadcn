import * as React from "react"
import { createRoot } from "react-dom/client"
import { Combobox, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxList, ComboboxTrigger } from "./generated/components/combobox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const kind = new URLSearchParams(location.search).get("kind") ?? "external"
const portal = kind.startsWith("portal")
const items = ["Apple", "Banana"]
installDocumentTheme("nova", "light")

function Scene() {
  const form = React.useRef<HTMLFormElement>(null)
  const events = React.useRef<string[]>([])
  React.useLayoutEffect(() => {
    Object.assign(window, {
      comboboxValidationRun(action: string) {
        if (action === "check") return form.current!.checkValidity()
        if (action === "report") return form.current!.reportValidity()
        form.current!.requestSubmit()
        return null
      },
      comboboxValidationEvents: () => events.current,
    })
  }, [])
  const editor = <ComboboxInput showTrigger={!kind.endsWith("no-disclosure")} aria-label="Fruit" data-testid="editor" />
  return (
    <form ref={form} id="fruit-form" style={{ margin: 32, width: 250 }}
      onInvalid={event => events.current.push((event.target as HTMLInputElement).name)}
      onSubmit={event => { event.preventDefault(); events.current.push("submit") }}
    >
      <button type="button" data-testid="sentinel">Focus marker</button>
      {kind.endsWith("notes-first") && <input name="notes" required data-testid="notes" />}
      <fieldset disabled={kind.endsWith("fieldset")}>
        <Combobox items={items} name="fruit" required multiple={kind.endsWith("multiple")}
          readOnly={kind.endsWith("readonly")} disabled={kind.endsWith("disabled")}
          defaultValue={kind.endsWith("selected") ? "Apple" : undefined}
        >
          {portal ? <ComboboxTrigger data-testid="trigger">Choose fruit</ComboboxTrigger> : editor}
          <ComboboxContent style={{ animation: "none", transition: "none" }}>
            {portal && editor}
            <ComboboxList>
              {(item: string) => <ComboboxItem key={item} value={item}>{item}</ComboboxItem>}
            </ComboboxList>
          </ComboboxContent>
        </Combobox>
      </fieldset>
      <button type="submit" data-testid="submit">Save</button>
    </form>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
