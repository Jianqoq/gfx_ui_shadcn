import * as React from "react"
import { createRoot } from "react-dom/client"
import { Combobox as BaseCombobox } from "@base-ui/react"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import {
  Combobox, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxList,
} from "./generated/components/combobox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const authoredRows = params.get("rows") === "authored"
const observed: [string, boolean | string | null, string][] = []
const rows = [["Amber", "Berry", "Cherry"], ["Date"], ["Elder", "Fig"]]
const items = rows.flat()
const rowStyle = { display: "grid", gridTemplateColumns: "repeat(3, minmax(0, 1fr))" }

installDocumentTheme(params.get("style") ?? "nova", params.get("palette") ?? "light")

function option(value: string) {
  return <ComboboxItem
    key={value} value={value} data-testid={value}
    disabled={value === "Berry"}
  >{value}</ComboboxItem>
}

function Scene() {
  const [direction, setDirection] = React.useState<"ltr" | "rtl">(
    params.get("direction") === "rtl" ? "rtl" : "ltr",
  )
  React.useEffect(() => {
    Object.assign(window, { setComboboxGridDirection: setDirection, comboboxGridEvents: observed })
  }, [])

  return <DirectionProvider direction={direction}>
    <main style={{ padding: 24, width: 380 }}>
      <Combobox
        items={items} filter={null} grid defaultInputValue="ab"
        loopFocus={params.get("loop") !== "false"}
        onOpenChange={(open, detail) => observed.push(["open", open, detail.reason])}
        onValueChange={(value, detail) => observed.push(["value", value, detail.reason])}
        onItemHighlighted={(value, detail) => observed.push(["highlight", value ?? null, detail.reason])}
      >
        <ComboboxInput aria-label="Swatch" data-testid="input" />
        <ComboboxContent>
          <ComboboxList data-testid="list">
            {authoredRows
              ? rows.map(row => <BaseCombobox.Row key={row[0]} style={rowStyle}>
                  {row.map(option)}
                </BaseCombobox.Row>)
              : items.map(option)}
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
    </main>
  </DirectionProvider>
}

createRoot(document.getElementById("root")!).render(<Scene />)
