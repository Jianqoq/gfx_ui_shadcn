import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { ButtonGroup, ButtonGroupText, ButtonGroupSeparator } from "./generated/components/button-group"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")
const orientation = query.get("orientation") === "vertical" ? "vertical" : "horizontal"

function Scene() {
  return <main style={{ display: "flex", flexDirection: "column", alignItems: "start", padding: 24, gap: 16 }}>
    <Button data-testid="before" variant="outline">Before</Button>
    <ButtonGroup orientation={orientation} aria-label="Modifiers">
      <ButtonGroupText data-testid="text">Filter</ButtonGroupText>
      <Button data-testid="left" variant="outline">Left</Button>
      <ButtonGroupSeparator data-testid="separator" orientation={orientation === "vertical" ? "horizontal" : "vertical"} />
      <div data-testid="plain" style={{ width: 24, minHeight: 24 }}>or</div>
      <button data-testid="authored" type="button" style={{ paddingInline: 8 }}>Authored</button>
      <Button data-testid="disabled" variant="outline" disabled>Disabled</Button>
      <Button data-testid="right" variant="outline">Right</Button>
    </ButtonGroup>
    <Button data-testid="after" variant="outline">After</Button>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
