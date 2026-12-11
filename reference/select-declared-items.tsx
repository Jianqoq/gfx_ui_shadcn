import { useEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

type Choice = string | null
type Selection = Choice | Choice[]
type Entry = { value: Choice, label: string | null }
type Change = { value: Selection, reason: string }

const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const mode = query.get("mode") ?? "flat"
const multiple = mode === "multiple"
const nullable = mode === "nullable"
const labels: Entry[] = [
  { value: "a", label: "Catalog alpha" },
  { value: "a", label: "Duplicate alpha" },
  { value: "b", label: "Catalog bravo" },
]
const nullLabel: Entry = { value: null, label: "No preference" }
const initial = nullable ? [nullLabel, ...labels] : labels
const items = [
  { id: "a", value: "a", label: "Mounted alpha" },
  ...(nullable ? [{ id: "null", value: null, label: "Mounted none" }] : []),
  { id: "b", value: "b", label: "Mounted bravo" },
]
const vars = THEMES.find(theme => theme.name === "neutral")!.cssVars.light
const tokens = Object.fromEntries(Object.entries(vars).map(([key, value]) => ["--" + key, value]))
const format = (value: Choice) => "Formatted " + value?.toUpperCase()
const compare = (item: Choice, selected: Choice) => item?.toLowerCase() === selected?.toLowerCase()

function declared(catalog: Entry[]) {
  if (mode === "bare") return undefined
  if (mode === "record") {
    const result: Record<string, string | null> = {}
    for (const { value, label } of catalog) {
      const key = String(value)
      if (!(key in result)) result[key] = label
    }
    return result
  }
  if (mode === "grouped") {
    return [
      { label: "First", items: catalog.slice(0, 1) },
      { label: "Second", items: catalog.slice(1) },
    ]
  }
  return catalog
}

function Scene() {
  const [catalog, setCatalog] = useState(initial)
  const [value, setValue] = useState<Selection>(multiple ? ["b", "a"] : nullable ? null : mode === "comparison" ? "A" : "a")
  const [events, setEvents] = useState<Change[]>([])
  useEffect(() => {
    const dispatch = (event: Event) => {
      switch ((event as CustomEvent<string>).detail) {
        case "rename-closed":
          setCatalog(initial.map((item, index) => ({
            ...item,
            label: item.value === null ? "Automatic" : item.value === "b" ? "Renamed bravo" : index === 0 ? "" : item.label,
          })))
          break
        case "remove-label":
          setCatalog(initial.filter(item => item.value === "b"))
          break
        case "restore-labels":
          setCatalog(initial)
          break
      }
    }
    window.addEventListener("select-declared-command", dispatch)
    return () => window.removeEventListener("select-declared-command", dispatch)
  }, [])
  return <form data-testid="form" className={style}
    style={{ ...tokens, padding: "100px 48px 0", minHeight: "100vh", background: "var(--background)", color: "var(--foreground)" }}>
    <Select name="choice" required modal={false} multiple={multiple} value={value} items={declared(catalog)}
      itemToStringLabel={mode === "formatter" ? format : undefined}
      isItemEqualToValue={mode === "comparison" ? compare : undefined}
      onValueChange={(next: Selection, details) => {
        setEvents(events => [...events, { value: next, reason: details.reason }])
        setValue(next)
      }}>
      <SelectTrigger aria-label="Choice" data-testid="trigger" style={{ width: 240 }}>
        <SelectValue data-testid="value" placeholder="Choose" />
      </SelectTrigger>
      <SelectContent alignItemWithTrigger={query.has("aligned")} style={tokens}>
        {items.map(item => <SelectItem key={item.id} data-testid={item.id} value={item.value}>{item.label}</SelectItem>)}
      </SelectContent>
    </Select>
    <output hidden data-testid="metadata">{JSON.stringify({ value, events })}</output>
  </form>
}
createRoot(document.getElementById("root")!).render(<Scene />)
