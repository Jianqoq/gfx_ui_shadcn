import { useLayoutEffect, useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { DirectionProvider } from "./generated/components/direction"
import { Switch } from "./generated/components/switch-rtl"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

type Direction = "ltr" | "rtl"
type Scopes = { inline: Direction, context: Direction }
declare global {
  interface Window { setSwitchScopes: (patch: Partial<Scopes>) => void }
}

const parameters = new URLSearchParams(location.search)
installDocumentTheme(parameters.get("style") ?? "nova", parameters.get("mode") ?? "light")
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)

function Scene() {
  const [scopes, setScopes] = useState<Scopes>({ inline: "ltr", context: "ltr" })
  const [changes, setChanges] = useState(0)
  useLayoutEffect(() => {
    window.setSwitchScopes = patch => flushSync(() => setScopes(current => ({ ...current, ...patch })))
  }, [])
  return <DirectionProvider direction={scopes.context}>
    <main style={{ position: "relative", minHeight: "100vh", background: "var(--background)" }}>
      <Button data-testid="before" size="sm" variant="outline" style={at(18, 32)}>Before</Button>
      <div dir={scopes.inline} style={{ position: "absolute", inset: 0, pointerEvents: "none" }}>
        <Switch data-testid="primary" aria-label="Alerts"
          style={{ ...at(117, 37), pointerEvents: "auto" }}
          onCheckedChange={() => setChanges(count => count + 1)} />
        <div dir="ltr" style={{ ...at(184, 39), width: 44, height: 30 }}>
          <Switch data-testid="small" aria-label="Nested" size="sm" defaultChecked style={at(0, 0)} />
        </div>
        <Switch data-testid="disabled" aria-label="Disabled" disabled size="sm" defaultChecked
          style={at(117, 88)} />
      </div>
      <output data-testid="changes" hidden>{changes}</output>
    </main>
  </DirectionProvider>
}

createRoot(document.getElementById("root")!).render(<Scene />)
