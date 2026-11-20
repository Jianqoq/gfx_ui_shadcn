import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { ButtonGroup, ButtonGroupSeparator } from "./generated/components/button-group"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")
const orientation = query.get("orientation") === "vertical" ? "vertical" : "horizontal"

function Scene() {
  const [phase, setPhase] = React.useState(0)
  const axis = phase === 0 ? "vertical" : "horizontal"
  const visual = phase === 2 ? { "data-orientation": "vertical" } :
    phase === 3 ? { "data-orientation": null } : {}
  return <main data-phase={phase} style={{ display: "flex", flexDirection: "column", alignItems: "start", gap: 16, padding: 20 }}>
    <ButtonGroup data-group orientation={orientation} style={{ width: 300 }}>
      <Button variant="outline" data-case="before" style={{width: 80}}>Before</Button>
      <ButtonGroupSeparator data-case="default-divider"/>
      <ButtonGroupSeparator data-case="live-divider" orientation={axis} aria-orientation="vertical" {...visual}/>
      <ButtonGroupSeparator
        data-case="authored-divider"
        orientation={axis}
        render={<div role="group" aria-label="Custom divider" tabIndex={0} style={{width: 48, height: 22}}/>}
      ><span data-authored>Mid</span></ButtonGroupSeparator>
      <Button variant="outline" data-case="after" style={{width: 80}}>After</Button>
    </ButtonGroup>
    <Button variant="outline" onClick={() => setPhase((phase + 1) % 4)}>Next layout</Button>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
