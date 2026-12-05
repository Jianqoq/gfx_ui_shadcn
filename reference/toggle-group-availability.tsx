import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { ToggleGroup, ToggleGroupItem } from "./generated/components/toggle-group"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const mode = params.get("mode") === "dark" ? "dark" : "light"
const scenario = params.get("scenario") ?? "live"
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(tokens).map(([key, value]) => ["--" + key, value]))
const members = ["a", "b", "c"]

function Scene() {
  const [order, setOrder] = React.useState(scenario === "empty" ? [] : members)
  const [available, setAvailable] = React.useState(scenario === "blocked" ? "" : "abc")
  const [disabled, setDisabled] = React.useState(false)
  const [values, setValues] = React.useState<string[]>([])
  return (
    <main className={mode === "dark" ? "dark" : ""} style={{
      ...theme, background: "var(--background)", color: "var(--foreground)",
      minHeight: "100vh", padding: 24, display: "flex", flexDirection: "column", gap: 16, alignItems: "start",
    }}>
      <div className="flex items-center gap-4">
        <Button variant="outline" data-testid="before">Before</Button>
        <ToggleGroup aria-label="Availability" data-testid="group" variant="outline"
          spacing={0} disabled={disabled} onValueChange={setValues}>
          {order.map(id => <ToggleGroupItem key={id} value={id} data-testid={id}
            disabled={!available.includes(id)}>{id.toUpperCase()}</ToggleGroupItem>)}
        </ToggleGroup>
        <Button variant="outline" data-testid="after">After</Button>
      </div>
      <div className="flex gap-2">
        <Button data-testid="disable-b" variant="outline" onClick={() => setAvailable("ac")}>Disable B</Button>
        <Button data-testid="enable-b" variant="outline" onClick={() => setAvailable("b")}>Enable B</Button>
        <Button data-testid="toggle-group" variant="outline" onClick={() => setDisabled(!disabled)}>Group state</Button>
      </div>
      <div className="flex gap-2">
        <Button data-testid="populate" variant="outline" onClick={() => { setAvailable("bc"); setOrder(members) }}>Populate</Button>
        <Button data-testid="clear" variant="outline" onClick={() => setOrder([])}>Clear</Button>
        <Button data-testid="reverse" variant="outline" onClick={() => setOrder(order.toReversed())}>Reverse</Button>
        <Button data-testid="remove-c" variant="outline" onClick={() => setOrder(order.filter(id => id !== "c"))}>Remove C</Button>
        <Button data-testid="move-first-last" variant="outline" onClick={() => setOrder([...order.slice(1), ...order.slice(0, 1)])}>Move first</Button>
      </div>
      <output data-testid="selection" data-values={JSON.stringify(values)}/>
    </main>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
