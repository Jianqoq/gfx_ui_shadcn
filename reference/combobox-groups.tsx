import * as React from "react"
import { createRoot } from "react-dom/client"
import { Combobox, ComboboxContent, ComboboxGroup, ComboboxInput, ComboboxItem, ComboboxLabel, ComboboxList } from "./generated/components/combobox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

type Stage = "initial" | "rename" | "remove" | "move" | "restore"
const style = new URLSearchParams(location.search).get("style") ?? "nova"
installDocumentTheme(style, "light")

function Scene() {
  const [stage, setStage] = React.useState<Stage>("initial")
  React.useLayoutEffect(() => {
    Object.assign(window, { setComboboxGroupStage: setStage })
  }, [])
  const label = (
    <ComboboxLabel id={stage === "rename" ? "equities" : "stocks"}>
      {stage === "rename" ? "Equities" : "Stocks"}
    </ComboboxLabel>
  )
  return (
    <main style={{ width: 220, margin: 32 }}>
      <Combobox open>
        <ComboboxInput aria-label="Instrument" />
        <ComboboxContent style={{ animation: "none", transition: "none" }}>
          <ComboboxList>
            <ComboboxGroup data-testid="first">
              <div>{stage !== "remove" && stage !== "move" && label}</div>
              <ComboboxItem value="AAPL">AAPL</ComboboxItem>
            </ComboboxGroup>
            <ComboboxGroup data-testid="second">
              {stage === "move" && label}
              <ComboboxGroup data-testid="nested">
                <ComboboxLabel id="assets">Digital assets</ComboboxLabel>
                <ComboboxItem value="BTCUSDT">BTCUSDT</ComboboxItem>
              </ComboboxGroup>
            </ComboboxGroup>
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
