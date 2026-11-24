import * as React from "react"
import { createRoot } from "react-dom/client"
import { Combobox, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxList } from "./generated/components/combobox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

type Choice = string | string[] | null
const items = ["Apple", "Banana", "Cherry"]
const kind = new URLSearchParams(location.search).get("kind") ?? "single"
const multiple = kind === "multiple"
const initial = multiple ? ["Apple"] : (kind === "empty" || kind === "cancelled-empty") ? null : "Apple"

installDocumentTheme("nova", "light")

function Scene() {
  const [disabled, setDisabled] = React.useState(false)
  const [value, setValue] = React.useState<Choice>(initial)
  const events = React.useRef<object[]>([])
  React.useLayoutEffect(() => {
    Object.assign(window, {
      setComboboxFormDisabled: setDisabled,
      readComboboxFormEvents: () => events.current,
    })
  }, [])

  return (
    <form style={{ width: 250, margin: 32 }}
      onSubmit={event => {
        event.preventDefault()
        events.current.push({ type: "submit", data: [...new FormData(event.currentTarget)] })
      }}
      onReset={() => events.current.push({ type: "reset" })}
    >
      <input aria-label="Notes" name="notes" defaultValue="example" />
      <fieldset disabled={disabled}>
        <Combobox
          items={items}
          multiple={multiple}
          {...(kind === "controlled" ? { value } : { defaultValue: initial })}
          name="fruit"
          required
          submitOnItemClick={kind !== "manual"}
          itemToStringValue={(item: string) => "wire:" + item}
          onValueChange={(next: Choice, details) => {
            events.current.push({ type: "value", value: next })
            if (kind.startsWith("cancelled")) details.cancel()
            if (kind === "controlled") setValue(next)
          }}
        >
          <ComboboxInput aria-label="Fruit" data-testid="editor" />
          <ComboboxContent style={{ animation: "none", transition: "none" }}>
            <ComboboxList>
              {(item: string) => <ComboboxItem key={item} value={item}>{item}</ComboboxItem>}
            </ComboboxList>
          </ComboboxContent>
        </Combobox>
      </fieldset>
    </form>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
