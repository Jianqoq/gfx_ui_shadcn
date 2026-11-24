import * as React from "react"
import { createRoot } from "react-dom/client"
import { Combobox, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxList, ComboboxTrigger } from "./generated/components/combobox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const items = ["Apple", "Banana"]
const kind = new URLSearchParams(location.search).get("kind") ?? "external"
const portal = kind.startsWith("portal")
const hasDefault = kind.endsWith("default") || kind === "disabled-first"
installDocumentTheme("nova", "light")

function Scene() {
  const submitted = React.useRef<string[]>([])
  React.useLayoutEffect(() => {
    Object.assign(window, { comboboxImplicitSubmissions: () => submitted.current })
  }, [])
  const editor = <ComboboxInput data-testid="editor" aria-label="Fruit" />
  return (
    <form id="fruit-form" style={{ margin: 32, width: 250 }}
      onSubmit={event => {
        event.preventDefault()
        submitted.current.push((event.nativeEvent as SubmitEvent).submitter?.getAttribute("data-testid") ?? "form")
      }}
    >
      {kind === "notes" && <input name="notes" aria-label="Notes" />}
      <Combobox items={items} name="fruit" form={kind.startsWith("portal-explicit") ? "fruit-form" : undefined}>
        {portal ? <ComboboxTrigger>Choose fruit</ComboboxTrigger> : editor}
        <ComboboxContent style={{ animation: "none", transition: "none" }}>
          {portal && editor}
          <ComboboxList>
            {(item: string) => <ComboboxItem key={item} value={item}>{item}</ComboboxItem>}
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
      {hasDefault && <>
        <button type="submit" data-testid="primary" disabled={kind === "disabled-first"}>Primary</button>
        <button type="submit" data-testid="secondary">Secondary</button>
      </>}
    </form>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
