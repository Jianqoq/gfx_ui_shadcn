import { useEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars.light
const tokens = Object.fromEntries(Object.entries(variables).map(([key, value]) => ["--" + key, value]))
const multiple = query.has("multiple")
type Value = { key: string, item: boolean }
const keys = ["a", "b", "c", "d"]
const options = Object.fromEntries(keys.map(key => [key, { key, item: true }]))
const title = (value: Value) => `${value.item ? "Option" : "Stored"} ${value.key.toUpperCase()}`
const wire = (value: Value) => `${value.item ? "option" : "stored"}:${value.key}`
const compare = (item: Value, selected: Value) => item.item && item.key === selected.key
const stored = (key: string): Value => ({ key, item: false })

function Scene() {
  const [order, setOrder] = useState(keys)
  const [value, setValue] = useState<Value | Value[] | null>(multiple ? [stored("a"), stored("b")] : stored("b"))
  const [events, setEvents] = useState([])
  useEffect(() => {
    const apply = (event: Event) => {
      switch ((event as CustomEvent<string>).detail) {
        case "publish": setValue(multiple ? [stored("b"), stored("c")] : stored("c")); break
        case "reorder": setOrder(items => ["c", ...items.filter(key => key !== "c")]); break
        case "remove-unselected": setOrder(items => items.filter(key => key !== "d")); break
        case "clear": setValue(null); break
      }
    }
    window.addEventListener("comparison-command", apply)
    return () => window.removeEventListener("comparison-command", apply)
  }, [])
  return <form data-testid="form" className={query.get("style") ?? "nova"}
    style={{ ...tokens, padding: "100px 48px 0", minHeight: "100vh", background: "var(--background)", color: "var(--foreground)" }}>
    <Select name="comparison" aria-label="Comparison" modal={false} multiple={multiple} value={value}
      itemToStringLabel={title} itemToStringValue={wire} isItemEqualToValue={compare}
      onValueChange={(next, details) => {
        setEvents(events => [...events, { value: next, reason: details.reason }])
        setValue(next)
      }}>
      <SelectTrigger aria-label="Comparison" data-testid="trigger" style={{ width: 240 }}>
        <SelectValue data-testid="value" placeholder="Choose" />
      </SelectTrigger>
      <SelectContent alignItemWithTrigger={query.has("aligned")} style={tokens}>
        {order.map(key => <SelectItem key={key} value={options[key]} data-testid={key}>{title(options[key])}</SelectItem>)}
      </SelectContent>
    </Select>
    <output hidden data-testid="metadata">{JSON.stringify({ value, events })}</output>
  </form>
}

createRoot(document.getElementById("root")!).render(<Scene />)
