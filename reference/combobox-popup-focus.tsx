import * as React from "react"
import { createRoot } from "react-dom/client"
import { Combobox, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxList, ComboboxTrigger } from "./generated/components/combobox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const mode = params.get("focus") ?? "default"
const external = params.has("external")
const explicitAnchor = React.createRef<HTMLButtonElement>()
const alternate = React.createRef<HTMLButtonElement>()
const editor = React.createRef<HTMLInputElement>()
const returnTarget = React.createRef<HTMLButtonElement>()
const actions = React.createRef<{ unmount: () => void }>()
const items = ["Apple", "Banana", "Cherry"]
const events: unknown[] = []

installDocumentTheme("nova", "light")

function focusPolicy(phase: "initial" | "final", ref: React.RefObject<HTMLButtonElement | null>) {
  if (mode === "auto") return true
  if (mode === "preserve") return false
  if (mode === "ref") return ref
  if (mode === "ref-editor") return phase === "initial" ? editor : ref
  if (mode.startsWith("resolve")) {
    return (type: string) => {
      events.push([phase, type])
      if (mode === "resolve-default") return true
      if (mode === "resolve-preserve") return
      return ref.current
    }
  }
}

function Scene() {
  const [open, setOpen] = React.useState(false)
  React.useLayoutEffect(() => {
    Object.assign(window, {
      popupFocusEvents: events,
      releasePopupFocus: () => actions.current?.unmount(),
    })
  }, [])
  const input = <ComboboxInput ref={editor} showTrigger={false} data-testid="editor" aria-label="Fruit" />
  return (
    <div style={{ position: "absolute", top: 150, left: 170, width: 190 }}>
      <button data-testid="outside" type="button">Outside</button>
      <Combobox
        items={items}
        open={open}
        actionsRef={actions}
        onOpenChange={(next, details) => {
          events.push(["request", next, details.reason])
          setOpen(next)
        }}
        onOpenChangeComplete={next => events.push(["complete", next])}
      >
        {external ? input : <ComboboxTrigger ref={explicitAnchor} data-testid="trigger">Fruit</ComboboxTrigger>}
        <ComboboxContent
          anchor={external ? undefined : explicitAnchor}
          initialFocus={focusPolicy("initial", alternate)}
          finalFocus={focusPolicy("final", returnTarget)}
        >
          <button ref={alternate} type="button" data-testid="alternate">Alternate</button>
          {!external && input}
          <ComboboxList>
            {(item: string) => <ComboboxItem key={item} value={item}>{item}</ComboboxItem>}
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
      <button ref={returnTarget} data-testid="return" type="button">Return target</button>
    </div>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
