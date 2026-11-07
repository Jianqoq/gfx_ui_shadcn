import * as React from "react"
import { createRoot } from "react-dom/client"
import type { GroupImperativeHandle, PanelImperativeHandle } from "react-resizable-panels"
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "./generated/components/resizable"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const orientation = params.get("orientation") === "vertical" ? "vertical" : "horizontal"
const direction = params.get("direction") === "rtl" ? "rtl" : "ltr"
const edges = params.get("edges") === "true"
const events: Array<[string, Record<string, number>]> = []

function Scene() {
  const group = React.useRef<GroupImperativeHandle>(null)
  const primary = React.useRef<PanelImperativeHandle>(null)
  const [wide, setWide] = React.useState(false)
  const [disabled, setDisabled] = React.useState(false)
  const [middle, setMiddle] = React.useState(true)
  React.useEffect(() => {
    Object.assign(window, {
      resizable: { group, primary, events, setWide, setDisabled, setMiddle },
    })
  }, [])
  return (
    <div style={{ position: "absolute", left: 32, top: 28, width: wide ? 560 : 500,
      height: wide ? 292 : 252, background: "var(--background)" }}
      dir={direction}>
      <ResizablePanelGroup id="group" groupRef={group} orientation={orientation} disabled={disabled}
        onLayoutChange={layout => events.push(["change", layout])}
        onLayoutChanged={layout => events.push(["commit", layout])}>
        <ResizablePanel id="primary" panelRef={primary} defaultSize="35%" minSize="20%"
          maxSize="60%" collapsible collapsedSize="5%" className="grid place-items-center bg-muted">
          Primary
        </ResizablePanel>
        {!edges && <ResizableHandle id="first" withHandle aria-label="Primary splitter" />}
        {middle && <ResizablePanel id="middle" defaultSize="40%" minSize={88}
          maxSize="55%" className="grid place-items-center">
          Middle
        </ResizablePanel>}
        {!edges && middle && <ResizableHandle id="second" aria-label="Last splitter" />}
        {edges && <div data-testid="static" style={{ flex: "0 0 24px", background: "var(--secondary)" }} />}
        <ResizablePanel id="last" minSize="50px" maxSize="85%"
          className="grid place-items-center bg-muted">Last</ResizablePanel>
      </ResizablePanelGroup>
    </div>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
