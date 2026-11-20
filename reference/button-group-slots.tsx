import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { ButtonGroup } from "./generated/components/button-group"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")
const orientation = query.get("orientation") === "vertical" ? "vertical" : "horizontal"

function Scene() {
  const [phase, select] = React.useState(0)
  const before = phase === 0 || phase === 4 ? {} : { "data-slot": null }
  const after = phase === 4 ? { "data-slot": null } : {}
  const middle = phase === 2 ? "" : phase === 3 ? "button-group" : undefined
  return <main data-phase={phase} style={{ display: "flex", flexDirection: "column", alignItems: "start", gap: 16, padding: 20 }}>
    <ButtonGroup data-group orientation={orientation} style={{ width: 250 }}>
      <Button variant="outline" data-case="before" style={{width: 80}} {...before}>Before</Button>
      <div data-case="middle" data-slot={middle} className="bg-muted" style={{width: 20, height: 16}}/>
      <Button variant="outline" data-case="after" style={{width: 80}} {...after}>After</Button>
    </ButtonGroup>
    <Button variant="outline" onClick={() => select((phase + 1) % 5)}>Next slot</Button>
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
