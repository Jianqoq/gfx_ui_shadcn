import * as React from "react"
import { createRoot } from "react-dom/client"
import { Combobox, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxList } from "./generated/components/combobox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const kind = new URLSearchParams(location.search).get("kind") ?? "wire"
const catalog = ["A", "B", "C", "G"]
const wires = { A: "sku-a", B: "sku-b", C: "shared", G: "ΟΣ" }
const labels = { A: "Display Alpha", B: "Display Beta", C: "Display Charlie", G: "Display Greek" }
const contents = { A: "Rendered One", B: "Rendered Two", C: "sku-a", G: "Rendered Four" }
const renderedOnly = kind === "static-rendered" || kind === "static-wire"
const multiple = kind === "multiple"
installDocumentTheme("nova", "light")

function Scene() {
  const [value, publish] = React.useState<string | string[] | null>(multiple ? ["A"] : null)
  const events = React.useRef<object[]>([])
  React.useLayoutEffect(() => {
    Object.assign(window, { comboboxAutofillEvents: () => events.current })
  }, [])
  function option(item: string) {
    return (
      <ComboboxItem key={item} value={item} disabled={kind === "disabled-option" && item === "B"}>
        <span>{contents[item]}</span>
      </ComboboxItem>
    )
  }
  return (
    <form>
      <Combobox
        items={renderedOnly ? undefined : catalog}
        name="fruit"
        autoComplete="country"
        multiple={multiple}
        disabled={kind === "disabled"}
        readOnly={kind === "readonly"}
        limit={kind === "limit" ? 1 : undefined}
        {...(kind === "controlled" || kind === "controlled-stale" ? { value } : { defaultValue: value })}
        itemToStringValue={(item: string) => wires[item]}
        itemToStringLabel={(item: string) => labels[item]}
        onValueChange={(next: string | string[], details) => {
          events.current.push({ type: "selection", value: next, reason: details.reason })
          if (kind === "cancelled") details.cancel()
          if (kind === "controlled") publish(next)
        }}
        onInputValueChange={(next: string, details) => {
          events.current.push({ type: "query", value: next, reason: details.reason })
        }}
      >
        <ComboboxInput data-testid="editor" aria-label="Fruit" />
        <ComboboxContent style={{ animation: "none", transition: "none" }}>
          {renderedOnly ? <ComboboxList>{catalog.map(option)}</ComboboxList>
            : <ComboboxList>{option}</ComboboxList>}
        </ComboboxContent>
      </Combobox>
    </form>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
