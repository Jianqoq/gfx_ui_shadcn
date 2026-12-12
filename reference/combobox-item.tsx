import { useRef, useState } from "react"
import { createRoot } from "react-dom/client"
import { Combobox, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxList } from "./generated/components/combobox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const items = ["Apple", "Pear"]

function Scene() {
  const first = useRef(true)
  const [calls, setCalls] = useState(0)
  return <div style={{ width: 620, height: 360, padding: 24, background: "var(--background)" }}>
    <div style={{ width: 240, display: "flex", flexDirection: "column" }}>
      <Combobox items={items} modal={false}>
        <ComboboxInput showTrigger={false} aria-label="Fruit" data-testid="input" />
        <ComboboxContent data-testid="popup">
          <ComboboxList>
            <ComboboxItem value="Apple"
              onClick={event => {
                setCalls(count => count + 1)
                if (first.current) {
                  first.current = false
                  event.preventBaseUIHandler()
                }
              }}
              render={(props, state) => <section {...props} style={{ ...props.style, height: 36 }} data-testid="apple"
                data-render-state={JSON.stringify(state)}>
                {props.children}
                <span data-testid="mark" aria-hidden style={{
                  position: "absolute", top: 8, right: 40, width: 6, height: 4,
                  pointerEvents: "none", background: "var(--foreground)",
                }} />
              </section>}
            >Apple</ComboboxItem>
            <ComboboxItem value="Pear">Pear</ComboboxItem>
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
    </div>
    <output data-testid="calls" hidden>{calls}</output>
  </div>
}

createRoot(document.getElementById("root")!).render(<Scene />)
