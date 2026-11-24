import * as React from "react"
import { createRoot } from "react-dom/client"
import { Combobox, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxList } from "./generated/components/combobox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

type Offset = Extract<NonNullable<React.ComponentProps<typeof ComboboxContent>["sideOffset"]>, Function>
const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const kind = query.get("kind") ?? "default"
const selected = kind === "selected" ? "Fruit 18" : undefined
const items = ["Blueberry", ...Array.from({length: 18}, (_, i) => "Fruit " + (i + 1))]
const computedSideOffset: Offset = ({ side, positioner }) => (side === "top" ? 8 : 4) + positioner.height / 16
const computedAlignOffset: Offset = ({ anchor }) => anchor.width / 16
installDocumentTheme(style, "light")

function Scene() {
  const [open, setOpen] = React.useState(kind !== "keyboard" && kind !== "selected")
  const [inputValue, setInputValue] = React.useState(selected ?? "")
  const anchor = React.useRef<HTMLDivElement>(null)
  const horizontal = kind === "horizontal"
  React.useLayoutEffect(() => {
    Object.assign(window, { setComboSpaceOpen: (next: boolean) => {
      if (next) setInputValue("Blueberry")
      setOpen(next)
    } })
  }, [])
  return (
    <main>
      <div style={{ position: "absolute", left: horizontal ? 155 : 36, top: horizontal ? 84 : 132, width: horizontal ? 116 : 160 }} ref={anchor} data-testid="anchor-shell">
        <Combobox items={items} defaultValue={selected} open={open} onOpenChange={setOpen} inputValue={inputValue} onInputValueChange={setInputValue}>
          <ComboboxInput data-testid="editor" aria-label="Fruit" />
          <ComboboxContent
            data-testid="popup"
            anchor={horizontal ? anchor : undefined}
            side={horizontal ? "right" : "bottom"}
            sideOffset={kind === "callback" ? computedSideOffset : 6}
            alignOffset={kind === "callback" ? computedAlignOffset : 0}
            style={{ animation: "none", transition: "none", ...(horizontal ? { width: 220 } : {}) }}
          >
            <ComboboxList data-testid="list">
              {(item: string) => <ComboboxItem key={item} value={item}>{item}</ComboboxItem>}
            </ComboboxList>
          </ComboboxContent>
        </Combobox>
      </div>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
