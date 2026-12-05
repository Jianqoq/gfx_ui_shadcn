import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Toggle } from "./generated/components/toggle"
import { ToggleGroup, ToggleGroupItem } from "./generated/components/toggle-group"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light"
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(tokens).map(([key, value]) => ["--" + key, value]))
const ambient = mode === "dark" ? "#63b5a3" : "#24716a"
const explicit = mode === "dark" ? "#ed91ca" : "#a12676"
const inline: React.CSSProperties = { display: "inline-flex", alignItems: "center", gap: 4 }

function Icon(props: React.ComponentProps<"svg">) {
  return <svg data-part="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" {...props}>
    <path d="M5 12h14M12 5v14"/>
  </svg>
}

function Scene() {
  const [size, setSize] = React.useState<"sm" | "lg">("sm")
  const [marker, setMarker] = React.useState<string | undefined>("inline-start")
  const [events, setEvents] = React.useState<string[]>([])
  const append = (event: string) => setEvents(current => [...current, event])
  return (
    <main className={mode === "dark" ? "dark" : ""} style={{
      ...theme, background: "var(--background)", color: ambient,
      minHeight: "100vh", padding: 24, display: "flex", flexDirection: "column", gap: 16, alignItems: "start",
    }}>
      <Toggle data-testid="plain" variant="outline" size={size} onPressedChange={value => append("toggle:" + value)}>
        <span style={inline} onClick={() => append("content")}>
          <Icon data-icon={marker} onClick={() => append("plain-svg")}/>
          <span data-part="label">Inherited</span>
        </span>
      </Toggle>
      <ToggleGroup variant="outline" size={size} spacing={0} onValueChange={() => append("group")}>
        <ToggleGroupItem value="explicit" data-testid="explicit" onPressedChange={() => append("item")}>
          <span style={{ ...inline, color: explicit }}>
            <Icon className="size-6" data-icon="inline-end" style={{pointerEvents: "auto"}}
              onClick={event => { event.stopPropagation(); append("explicit-svg") }}/>
            <span data-part="label" style={{ fontSize: 18, lineHeight: "22px", fontWeight: 700 }}>Explicit</span>
          </span>
        </ToggleGroupItem>
      </ToggleGroup>
      <div className="flex gap-2" style={{ color: "var(--foreground)" }}>
        <Button variant="outline" data-testid="marker" onClick={() => setMarker(marker === "inline-start" ? "inline-end" : undefined)}>Marker</Button>
        <Button variant="outline" data-testid="size" onClick={() => setSize("lg")}>Size</Button>
      </div>
      <output data-testid="events" data-values={JSON.stringify(events)} style={{ color: "var(--foreground)" }}>{events.join(" · ")}</output>
    </main>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
