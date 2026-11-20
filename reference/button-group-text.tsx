import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { ButtonGroup, ButtonGroupText } from "./generated/components/button-group"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")
type Phase = "initial" | "late" | "authored"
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
        style={phase === "authored" ? { color: "#47691f", fontSize: 17, lineHeight: "24px", fontWeight: 600 } : undefined}
        onClick={() => setPresses(p => p + 1)} />}>
        <span data-testid="render-label">Action</span>
      </ButtonGroupText>
      <Button data-testid="after" variant="outline">After</Button>
    </ButtonGroup>
    <output data-testid="presses">{presses}</output>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
