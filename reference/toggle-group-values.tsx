import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { ToggleGroup, ToggleGroupItem } from "./generated/components/toggle-group"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light"
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(tokens).map(([key, value]) => ["--" + key, value]))
const initial = [
  { id: "implicit", label: "Auto" },
  { id: "empty-a", label: "Empty A", value: "" },
  { id: "empty-b", label: "Empty B", value: "" },
  { id: "named", label: "Fixed", value: "fixed" },
]

function Scene() {
  const [items, setItems] = React.useState(initial)
  const [selection, setSelection] = React.useState<string[]>([])
  const [multiple, setMultiple] = React.useState(true)
  return (
    <main className={mode === "dark" ? "dark" : ""} style={{
      ...theme, background: "var(--background)", color: "var(--foreground)",
      minHeight: "100vh", padding: 24, display: "flex", flexDirection: "column", gap: 16, alignItems: "start",
    }}>
      <ToggleGroup variant="outline" multiple={multiple} onValueChange={setSelection}>
        {items.map(({ id, label, value }) => (
          <ToggleGroupItem key={id} data-testid={id} {...(value === undefined ? {} : { value })}>
            {label}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
      <div className="flex gap-2">
        <Button variant="outline" data-testid="reorder" onClick={() => setItems(items.toReversed())}>Reorder</Button>
        <Button variant="outline" data-testid="replace" onClick={() => setItems(items.map(item =>
          item.id === "empty-b" ? { ...item, id: "replacement" } : item
        ))}>Replace B</Button>
        <Button variant="outline" data-testid="single" onClick={() => setMultiple(false)}>Single</Button>
      </div>
      <output data-testid="selection" data-values={JSON.stringify(selection)}>Selection values: {selection.length}</output>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
