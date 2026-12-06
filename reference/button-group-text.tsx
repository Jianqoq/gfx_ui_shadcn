import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { ButtonGroup, ButtonGroupText } from "./generated/components/button-group"
import { Input } from "./generated/components/input"
import { Label } from "./generated/components/label"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")
const captionSizes = {
  authored: [17, 24],
  fractional: [17.375, 24],
  "off-grid": [22.37, 32],
  capped: [34, 42],
  "below-minimum": [13.75, 20],
} as const
type Phase = "initial" | "late" | keyof typeof captionSizes
declare global {
  interface Window { setGroupTextPhase: (phase: Phase) => void }
}

function Glyph({ name, authored }: { name: string; authored?: boolean }) {
  return <svg data-testid={name} className={authored ? "size-[20px] h-[18px]" : undefined}
    width="24" height="24" viewBox="0 0 24 24"><rect width="24" height="24" fill="currentColor" /></svg>
}

function Scene() {
  const [phase, setPhase] = React.useState<Phase>("initial")
  const [presses, setPresses] = React.useState(0)
  const size = phase === "initial" || phase === "late" ? undefined : captionSizes[phase]
  React.useEffect(() => { window.setGroupTextPhase = setPhase }, [])
  return <main data-phase={phase} style={{ padding: 24, fontFamily: "Inter", fontSize: 24, lineHeight: "32px",
    fontWeight: 700, color: phase === "initial" ? "#ae1939" : "#174bab" }}>
    <ButtonGroup>
      <ButtonGroupText data-testid="prefix">
        <span data-testid="prefix-label">Prefix</span>
        {phase !== "initial" && <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
          <span data-testid="late-label">Late child</span>
          <Glyph name="default-icon" />
          <Glyph name="authored-icon" authored />
        </span>}
      </ButtonGroupText>
      <ButtonGroupText data-testid="rendered" render={<button type="button" aria-label="Authored action"
        style={size && { color: "#47691f", fontSize: size[0], lineHeight: `${size[1]}px`, fontWeight: 600 }}
        onClick={() => setPresses(p => p + 1)} />}>
        <span data-testid="render-label">Action</span>
      </ButtonGroupText>
      <Button data-testid="after" variant="outline">After</Button>
    </ButtonGroup>
    <ButtonGroup aria-label="Account controls">
      <ButtonGroupText data-testid="account-label" render={<Label htmlFor="group-account" />}>
        <span data-testid="account-caption">Account</span>
      </ButtonGroupText>
      <Input data-testid="account-input" id="group-account" className="w-[136px]" />
    </ButtonGroup>
    <output data-testid="presses">{presses}</output>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
