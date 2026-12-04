import * as React from "react"
import { createRoot } from "react-dom/client"
import { Combobox, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxList, ComboboxTrigger } from "./generated/components/combobox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const side = new URLSearchParams(location.search).get("side") as "top" | "bottom" | "left" | "right"
const items = ["Apple", "Banana", "Cherry"]
const query = new URLSearchParams(location.search)
const multiple = query.has("multiple")
const portal = query.has("portal")
const editor = (
  <ComboboxInput data-testid="editor" aria-label="Fruit" showTrigger={!query.has("no-disclosure")} />
)
installDocumentTheme("nova", "light")

function Scene() {
  const [open, setOpen] = React.useState(false)
  const completions = React.useRef<boolean[]>([])
  const trigger = React.useRef<HTMLButtonElement>(null)
  const actions = React.useRef<{ unmount: () => void }>(null)
  React.useLayoutEffect(() => {
    Object.assign(window, {
      setComboboxMotionOpen: setOpen,
      unmountComboboxMotion: () => actions.current?.unmount(),
      comboboxMotionCompletions: completions.current,
    })
  }, [])
  return (
    <div style={{ position: "absolute", left: 390, top: 280, width: 170 }}>
      <Combobox
        items={items}
        multiple={multiple}
        open={open}
        onOpenChange={setOpen}
        actionsRef={query.has("manual") ? actions : undefined}
        onOpenChangeComplete={value => { completions.current.push(value) }}
      >
        {portal ? <ComboboxTrigger data-testid="trigger" ref={trigger}>Fruit</ComboboxTrigger> : editor}
        <ComboboxContent side={side} anchor={query.has("explicit-anchor") ? trigger : undefined}>
          {portal && editor}
          <ComboboxList>
            {(item: string) => <ComboboxItem key={item} value={item}>{item}</ComboboxItem>}
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
    </div>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
