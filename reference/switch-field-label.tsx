import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Field, FieldLabel } from "./generated/components/field"
import { Switch } from "./generated/components/switch"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light"
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(tokens).map(([key, value]) => [`--${key}`, value]))
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)

function Fixture() {
  return <main className={mode === "dark" ? "dark" : ""} style={{
    ...theme, minHeight: "100vh", position: "relative", background: "var(--background)",
    color: "var(--foreground)",
  }}>
    <Button data-testid="before" style={at(28, 12)} size="sm" variant="outline">Before</Button>
    <FieldLabel data-testid="group" style={{ ...at(28, 53), width: 246, height: 58 }}>
      <Field style={{ width: "100%", height: "100%", position: "relative" }}>
        <Button data-testid="peer" style={{ ...at(16, 13), width: 68 }} size="sm" variant="outline">Details</Button>
        <Switch data-testid="wrapped" aria-label="Wrapped" style={at(104, 18)} />
        <Switch data-testid="invalid" aria-label="Invalid" aria-invalid style={at(173, 18)} />
      </Field>
    </FieldLabel>
    <FieldLabel data-testid="bare" style={{ ...at(28, 133), width: 68, height: 30 }}>
      <Switch data-testid="bare-switch" aria-label="Bare label" style={at(16, 6)} size="sm" />
    </FieldLabel>
    <Switch data-testid="outside" aria-label="Outside" aria-invalid style={at(180, 139)} />
  </main>
}

createRoot(document.getElementById("root")!).render(<Fixture />)
