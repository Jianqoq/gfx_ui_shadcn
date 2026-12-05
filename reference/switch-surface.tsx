import { useState } from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Switch } from "./generated/components/switch"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light"
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(variables).map(([key, value]) => [`--${key}`, value]))
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)

function Fixture() {
  const [changes, setChanges] = useState(0)
  return <main className={mode === "dark" ? "dark" : ""} style={{
    ...theme, minHeight: "100vh", position: "relative", background: "var(--background)",
    color: "var(--foreground)",
  }}>
    <form id="owner">
      <Button data-testid="before" variant="outline" size="sm" style={at(24, 34)}>Before</Button>
      <Switch data-testid="alerts" aria-label="Alerts" style={at(112, 40)} name="alerts" required
        uncheckedValue="off" onCheckedChange={() => setChanges(count => count + 1)} />
      <Switch data-testid="disabled" aria-label="Disabled" style={at(112, 88)} disabled defaultChecked />
      <Switch data-testid="read-only" aria-label="Read only" style={at(190, 88)}
        size="sm" readOnly defaultChecked />
      <Switch data-testid="invalid" aria-label="Invalid" style={at(112, 145)} aria-invalid />
      <Switch data-testid="small" aria-label="Small" style={at(190, 145)} size="sm" />
      <Button data-testid="reset" type="reset" variant="outline" size="sm" style={at(24, 82)}>Reset</Button>
    </form>
    <output hidden data-testid="changes">{changes}</output>
  </main>
}

createRoot(document.getElementById("root")!).render(<Fixture />)
