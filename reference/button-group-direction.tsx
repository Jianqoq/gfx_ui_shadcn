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
  return <main style={{ display: "flex", flexDirection: "column", alignItems: "start", gap: 16, padding: 20 }}>
    {["inherited", "local"].map(name =>
      <ButtonGroup key={name} data-group={name} dir={name === "local" ? "ltr" : undefined} orientation={orientation}>
        {["First", "Second", "Last"].map(label =>
          <Button key={label} variant="outline" data-member={label}>{label}</Button>
        )}
      </ButtonGroup>
    )}
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
