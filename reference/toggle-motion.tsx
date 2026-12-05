import { useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Toggle } from "./generated/components/toggle"
import { ToggleGroup, ToggleGroupItem } from "./generated/components/toggle-group"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const mode = params.get("mode") === "dark" ? "dark" : "light"
const variant = params.get("variant") === "default" ? "default" : "outline"
const joined = params.get("variant") === "joined"
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(tokens).map(([key, value]) => ["--" + key, value]))

function Scene() {
  const [size, setSize] = useState<"default" | "lg">("default")
  return (
    <main className={mode === "dark" ? "dark" : ""} style={{
      ...theme, background: "var(--background)", color: "var(--foreground)",
      minHeight: "100vh", padding: 24, display: "flex", gap: 16, alignItems: "start",
    }}>
      <Button data-testid="before" variant="outline">Before</Button>
      {joined
        ? <ToggleGroup variant="outline" spacing={0}>
            <ToggleGroupItem value="first" data-testid="subject">Toggle</ToggleGroupItem>
            <ToggleGroupItem value="second" data-testid="next">Next</ToggleGroupItem>
          </ToggleGroup>
        : <Toggle data-testid="subject" variant={variant} size={size}>Toggle</Toggle>}
      <button hidden data-testid="reconfigure" onClick={() => flushSync(() => setSize("lg"))}>
        Enlarge Toggle
      </button>
      <Button data-testid="after" variant="outline">After</Button>
    </main>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
