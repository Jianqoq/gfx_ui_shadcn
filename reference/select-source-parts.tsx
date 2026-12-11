import { useCallback, useLayoutEffect, useRef, useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { THEMES } from "../upstream/themes"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import { Selects } from "./selects"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
const neutral = THEMES.find(theme => theme.name === "neutral")!.cssVars!
const theme = (mode: "light" | "dark") =>
  Object.fromEntries(Object.entries(neutral[mode]).map(([key, value]) => [`--${key}`, value]))

function PopupPhases() {
  const [open, setOpen] = useState(params.get("initial-open") === "true")
  const [offset, setOffset] = useState(4)
  const initial = useRef<HTMLOutputElement>(null)
  const completion = useRef<HTMLOutputElement>(null)
  const complete = useCallback((value: boolean) => {
    if (completion.current) {
      const events = JSON.parse(completion.current.value || "[]")
      completion.current.value = JSON.stringify([...events, value])
    }
  }, [])
  const dark = params.get("mode") === "dark"
  const recordFirstPopup = useCallback((popup: HTMLDivElement | null) => {
    if (popup && initial.current && !initial.current.value) {
      initial.current.value = JSON.stringify(
        ["open", "closed", "starting-style", "ending-style"].filter(a => popup.hasAttribute(`data-${a}`))
      )
    }
  }, [])
  useLayoutEffect(() => {
    const change = (event: Event) => flushSync(() => setOpen((event as CustomEvent<boolean>).detail))
    const reposition = (event: Event) => flushSync(() => setOffset((event as CustomEvent<number>).detail))
    document.addEventListener("select-fixture-open", change)
    document.addEventListener("select-fixture-offset", reposition)
    return () => {
      document.removeEventListener("select-fixture-open", change)
      document.removeEventListener("select-fixture-offset", reposition)
    }
  }, [])
  return <main className={`style-${style}${dark ? " dark" : ""}`} style={{...theme(dark ? "dark" : "light"), padding: 48}}>
    <output data-testid="initial-popup-phase" hidden ref={initial} />
    <output data-testid="select-completions" hidden ref={completion} />
    <Select defaultValue="apple" modal={false} open={open} onOpenChange={setOpen} onOpenChangeComplete={complete}>
      <SelectTrigger aria-label="Fruit"><SelectValue /></SelectTrigger>
      <SelectContent ref={recordFirstPopup} sideOffset={offset} alignItemWithTrigger={params.get("align") === "true"}>
        <SelectItem value="apple">Apple</SelectItem>
        <SelectItem value="banana">Banana</SelectItem>
      </SelectContent>
    </Select>
  </main>
}

createRoot(document.getElementById("root")!).render(
  params.has("popup-phases") ? <PopupPhases /> : <Selects style={style} theme={theme} />
)
