import * as React from "react"
import { createRoot } from "react-dom/client"
import { Toggle } from "./generated/components/toggle"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const mode = query.get("mode") === "dark" ? "dark" : "light"
installDocumentTheme(query.get("style") ?? "nova", mode)

function Scene() {
  const [pressed, setPressed] = React.useState(false)
  const [disabled, setDisabled] = React.useState(false)
  const [events, setEvents] = React.useState<string[]>([])
  const append = (id: string, next: boolean) =>
    setEvents(current => [...current, id + ":" + Number(next)])

  return (
    <main className={mode === "dark" ? "dark" : ""} style={{
      background: "var(--background)", color: "var(--foreground)",
      padding: 16, display: "flex", flexDirection: "column", gap: 8, alignItems: "start",
      minHeight: "100vh",
    }}>
      <Toggle data-testid="controlled" aria-label="Controlled bold" variant="outline" size="lg"
        pressed={pressed} disabled={disabled} onPressedChange={next => append("controlled", next)}>
        Bold
      </Toggle>
      <Toggle data-testid="uncontrolled" size="sm" defaultPressed={false}
        onPressedChange={next => append("uncontrolled", next)}>
        Italic
      </Toggle>
      <Toggle data-testid="custom" nativeButton={false} render={<div />}
        disabled={disabled} onPressedChange={next => append("custom", next)}>
        <span>Custom underline</span>
      </Toggle>
      <Toggle data-testid="veto" variant="outline" onPressedChange={(next, event) => {
        append("veto", next)
        event.cancel()
      }}>
        Veto
      </Toggle>
      <Toggle data-testid="disabled" defaultPressed disabled onPressedChange={next => append("disabled", next)}>
        Disabled
      </Toggle>
      <button data-testid="publish" onClick={() => setPressed(true)}>Publish pressed</button>
      <button data-testid="disable" onClick={() => setDisabled(true)}>Disable controls</button>
      <output data-testid="trace">{events.join(" ") || "Ready"}</output>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
