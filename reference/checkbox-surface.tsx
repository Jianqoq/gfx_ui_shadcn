import React, { useState } from "react"
import { createRoot } from "react-dom/client"
import { Checkbox } from "./generated/components/checkbox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") === "vega" ? "vega" : "nova"
const mode = params.get("mode") === "dark" ? "dark" : "light"
installDocumentTheme(style, mode)

const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)

function Scene() {
  const [changes, setChanges] = useState([0, 0, 0, 0])
  function checkbox(id: string, index: number, left: number, top: number) {
    const disabled = id === "disabled"
    const readOnly = id === "read-only"
    return <Checkbox aria-label={id} data-testid={id} disabled={disabled} readOnly={readOnly}
      defaultChecked={disabled || readOnly} style={at(left, top)}
      onCheckedChange={() => setChanges(old => old.map((value, i) => value + Number(i === index)))} />
  }
  return <main style={{ position: "relative", width: "100vw", height: "100vh", background: "var(--background)" }}>
    {checkbox("primary", 0, 56, 32)}
    {checkbox("disabled", 1, 120, 32)}
    {checkbox("read-only", 2, 184, 32)}
    <div style={{ ...at(56, 80), width: 44, height: 40, overflow: "hidden" }}>
      {checkbox("clipped", 3, 24, 12)}
    </div>
    <output data-testid="changes" hidden>{JSON.stringify(changes)}</output>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)