import { useEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const mode = query.get("mode") ?? "declared"
const multiple = mode === "multiple" || mode === "multiple-mounted"
const declared = mode !== "mounted" && mode !== "multiple-mounted"
const emptyWire = mode === "empty-wire"
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars.light
const tokens = Object.fromEntries(Object.entries(variables).map(([key, value]) => ["--" + key, value]))
const choices = [
  { id: "a", value: "a", label: "Alpha" },
  { id: "null", value: null, label: "None option" },
  { id: "b", value: "b", label: "Bravo" },
]

type Choice = string | null
type Selection = Choice | Choice[]
type Change = { value: Selection, reason: string }

const items = declared ? choices.map(item => item.value === null ? { ...item, label: "No preference" } : item) : undefined
const display = (item: Choice) => {
  if (item === null) throw new Error("label received null")
  return "Display " + item.toUpperCase()
}
const wire = (item: Choice) => {
  if (item === null) throw new Error("serialization received null")
  return emptyWire && item === "b" ? "" : "wire:" + item
}
const compare = (item: Choice, selected: Choice) => {
  if (item === null || selected === null) throw new Error("comparison received null")
  return item === selected
}


function Scene() {
  const [rows, setRows] = useState(choices)
  const [value, setValue] = useState<Selection>(multiple ? [] : null)
  const [events, setEvents] = useState<Change[]>([])
  useEffect(() => {
    const dispatch = (event: Event) => {
      switch ((event as CustomEvent<string>).detail) {
        case "null-first":
          setRows(rows => [choices[1], ...rows.filter(item => item.value !== null)])
          break
        case "remove-null":
          setRows(rows => rows.filter(item => item.value !== null))
          break
        case "publish-null":
          setValue(multiple ? ["a", null] : null)
          break
      }
    }
    window.addEventListener("select-null-command", dispatch)
    return () => window.removeEventListener("select-null-command", dispatch)
  }, [])
  return <form data-testid="form" className={style}
    style={{ ...tokens, padding: "100px 48px 0", minHeight: "100vh", background: "var(--background)", color: "var(--foreground)" }}>
    <Select name="choice" required modal={false} multiple={multiple} value={value}
      items={items} itemToStringLabel={display} itemToStringValue={wire} isItemEqualToValue={compare}
      onValueChange={(next: Selection, details) => {
        setEvents(events => [...events, { value: next, reason: details.reason }])
        setValue(next)
      }}>
      <SelectTrigger aria-label="Choice" data-testid="trigger" style={{ width: 240 }}>
        <SelectValue data-testid="value" placeholder="Choose" />
      </SelectTrigger>
      <SelectContent alignItemWithTrigger={query.has("aligned")} style={tokens}>
        {rows.map(item => <SelectItem key={item.id} data-testid={item.id} value={item.value}>{item.label}</SelectItem>)}
      </SelectContent>
    </Select>
    <output hidden data-testid="metadata">{JSON.stringify({ value, events })}</output>
  </form>
}
createRoot(document.getElementById("root")!).render(<Scene />)
