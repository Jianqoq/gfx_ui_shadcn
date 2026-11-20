import * as React from "react"
import { createRoot } from "react-dom/client"
import { Bubble, BubbleContent, BubbleReactions } from "./generated/components/bubble"
import { Combobox, ComboboxChip, ComboboxChips } from "./generated/components/combobox"
import { Select, SelectTrigger } from "./generated/components/select"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
type Phase = "initial" | "disabled" | "css-hidden" | "custom" | "restored"

function Scene() {
  const [phase, setPhase] = React.useState<Phase>("initial")
  React.useLayoutEffect(() => {
    const apply = (event: Event) => setPhase((event as CustomEvent<Phase>).detail)
    window.addEventListener("change-control-phase", apply)
    return () => window.removeEventListener("change-control-phase", apply)
  }, [])
  const custom = phase === "custom"
  const disabled = phase === "disabled"
  const hidden = phase === "css-hidden"
  return (
    <main data-phase={phase} style={{ padding: 32, display: "flex", flexDirection: "column", alignItems: "start", gap: 64 }}>
      <Bubble style={{ width: 210, height: 52 }}>
        <BubbleContent>Select a reaction</BubbleContent>
        <BubbleReactions data-probe="select">
          <Select disabled={disabled}>
            <SelectTrigger
              nativeButton={!custom}
              render={custom ? <span /> : undefined}
              style={hidden ? { display: "none" } : undefined}
              aria-label="Choose reaction"
            >Choose reaction</SelectTrigger>
          </Select>
        </BubbleReactions>
      </Bubble>
      <Bubble style={{ width: 210, height: 52 }}>
        <BubbleContent>Selected reaction</BubbleContent>
        <BubbleReactions data-probe="chip">
          <Combobox multiple defaultValue={["Like"]} disabled={disabled}>
            <ComboboxChips style={hidden ? { display: "none" } : undefined}>
              <ComboboxChip showRemove={!custom}>Like</ComboboxChip>
            </ComboboxChips>
          </Combobox>
        </BubbleReactions>
      </Bubble>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
