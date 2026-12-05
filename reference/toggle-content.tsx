import * as React from "react"
import { createRoot } from "react-dom/client"
import { Toggle } from "./generated/components/toggle"
import { ToggleGroup, ToggleGroupItem } from "./generated/components/toggle-group"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const mode = query.get("mode") === "dark" ? "dark" : "light"
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const variables = Object.fromEntries(Object.entries(tokens).map(([key, value]) => ["--" + key, value]))

function Scene() {
  const [events, setEvents] = React.useState<string[]>([])
  const append = (event: string) => setEvents(current => [...current, event])
  return (
    <main className={mode === "dark" ? "dark" : ""} style={{
      ...variables, background: "var(--background)", color: "var(--foreground)",
      minHeight: "100vh", padding: 24, display: "flex", flexDirection: "column", gap: 16, alignItems: "start",
    }}>
      <Toggle aria-label="Custom Toggle" data-testid="toggle" variant="outline"
        onPressedChange={pressed => append("change:" + pressed)}>
        <span onClick={() => append("wrapper")}>
          <span data-testid="child" onClick={() => append("child")}>Click target</span>{" "}
          <span data-testid="passive">Mate</span>
        </span>
        <span data-testid="stopped" onClick={event => { event.stopPropagation(); append("stopped") }}>Stop</span>
      </Toggle>
      <ToggleGroup variant="outline" onValueChange={value => append("group:" + value.join(","))}>
        <ToggleGroupItem aria-label="Grouped Toggle" data-testid="item" value="item"
          onPressedChange={pressed => append("item:" + pressed)}>
          <span data-testid="group-child" onClick={() => append("group-child")}>Grouped target</span>
        </ToggleGroupItem>
      </ToggleGroup>
      <output data-testid="events">{events.join(" ")}</output>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
