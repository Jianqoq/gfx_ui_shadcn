import * as React from "react"
import { createRoot } from "react-dom/client"
import { Combobox, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxList } from "./generated/components/combobox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const side = new URLSearchParams(location.search).get("side") as "top" | "bottom" | "left" | "right"
const items = ["Apple", "Banana", "Cherry"]
installDocumentTheme("nova", "light")

function Scene() {
  const [open, setOpen] = React.useState(false)
  React.useLayoutEffect(() => {
    Object.assign(window, { setComboboxMotionOpen: setOpen })
  }, [])
  return (
    <div style={{ position: "absolute", left: 390, top: 280, width: 170 }}>
      <Combobox items={items} open={open} onOpenChange={setOpen}>
        <ComboboxInput data-testid="editor" aria-label="Fruit" />
        <ComboboxContent side={side}>
          <ComboboxList>
            {(item: string) => <ComboboxItem key={item} value={item}>{item}</ComboboxItem>}
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
    </div>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
