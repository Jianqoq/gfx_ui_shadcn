import { useEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

type Selection = string | null | string[]
type Change = { value: Selection, reason: string }
const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const mode = query.get("mode") ?? "rich"
const multiple = mode === "multiple"
const rich = mode === "rich" || multiple
const optional = mode === "optional"
const labels = [{ value: "a", label: "Alpha" }, { value: "b", label: "Bravo" }]
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars.light
const tokens = Object.fromEntries(Object.entries(variables).map(([key, value]) => ["--" + key, value]))
const caption = (value: Selection) => Array.isArray(value)
  ? "Desk count " + value.length
  : value === null ? "Pick a desk" : "Desk " + value.toUpperCase()

function Scene() {
  const [value, setValue] = useState<Selection>(multiple ? [] : null)
  const [events, setEvents] = useState<Change[]>([])
  useEffect(() => {
    const dispatch = (event: Event) => {
      switch ((event as CustomEvent<string>).detail) {
        case "publish-a": setValue(multiple ? ["b", "a"] : "a"); break
        case "publish-b": setValue(multiple ? ["b"] : "b"); break
        case "clear": setValue(multiple ? [] : null); break
      }
    }
    window.addEventListener("select-value-command", dispatch)
    return () => window.removeEventListener("select-value-command", dispatch)
  }, [])
  return <form data-testid="form" className={style}
    style={{ ...tokens, padding: "100px 48px 0", minHeight: "100vh", background: "var(--background)", color: "var(--foreground)" }}>
    <Select name="choice" required modal={false} multiple={multiple} items={labels} value={value}
      itemToStringValue={optional ? (value: string) => value === "b" ? "" : value : undefined}
      onValueChange={(next: Selection, details) => {
        setEvents(events => [...events, { value: next, reason: details.reason }])
        setValue(next)
      }}>
      <SelectTrigger aria-label="Choice" data-testid="trigger" style={{ width: 240 }}>
        {optional ? <SelectValue data-testid="value" />
          : rich ? <SelectValue data-testid="value" placeholder="Choose"
              render={(props, state) => <section {...props}
                style={{ ...props.style, display: "flex", alignItems: "center", gap: 6, paddingLeft: state.placeholder ? 7 : 11 }}
              />}>
              {(value: Selection) => <>
                <span aria-hidden data-testid="glyph" style={{ display: "block", width: 12, height: 12, flexShrink: 0, background: "currentColor" }} />
                <span data-testid="caption">{caption(value)}</span>
              </>}
            </SelectValue>
          : <SelectValue data-testid="value" placeholder="Choose">
              {mode === "static" ? "Trading desk" : caption}
            </SelectValue>}
      </SelectTrigger>
      <SelectContent data-testid="popup" alignItemWithTrigger={query.has("aligned")} style={tokens}>
        {labels.map(item => <SelectItem key={item.value} data-testid={item.value} value={item.value}>{item.label}</SelectItem>)}
      </SelectContent>
    </Select>
    <output hidden data-testid="metadata">{JSON.stringify({ value, events })}</output>
  </form>
}
createRoot(document.getElementById("root")!).render(<Scene />)
