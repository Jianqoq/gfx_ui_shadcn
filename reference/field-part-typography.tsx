import React, { useLayoutEffect, useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import {
  Field, FieldContent, FieldDescription, FieldError, FieldLegend, FieldSeparator, FieldTitle,
} from "./generated/components/field"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const profile = new URLSearchParams(location.search)
const style = profile.get("style") ?? "nova"
const mode = profile.get("mode") ?? "light"
installDocumentTheme(style, mode)

type Phase = "initial" | "invalid" | "override" | "theme"
declare global {
  interface Window {
    setFieldTypography: (phase: Phase) => void
  }
}

const position = (top: number): React.CSSProperties => ({
  position: "absolute", top, left: 0, width: 352,
})

function App() {
  const [phase, update] = useState<Phase>("initial")
  useLayoutEffect(() => {
    window.setFieldTypography = next => flushSync(() => update(next))
  }, [])
  useLayoutEffect(() => {
    installDocumentTheme(style, phase === "theme" ? (mode === "dark" ? "light" : "dark") : mode)
  }, [phase])
  const invalid = phase === "invalid" || phase === "override"
  const feedbackStyle = phase === "override"
    ? { ...position(116), color: "#178452", fontSize: 22, lineHeight: "27px" }
    : position(116)
  return <main style={{
    position: "absolute", inset: 0, background: "var(--background)",
    color: "#245bc3", fontSize: 20, lineHeight: "32px", fontWeight: 700,
  }}>
    <fieldset style={{ ...position(20), left: 24 }}>
      <FieldLegend><span data-testid="legend">Account legend</span></FieldLegend>
    </fieldset>
    <Field style={{ ...position(70), left: 24 }} data-invalid={invalid} data-disabled={invalid}>
      <FieldContent style={position(0)}>
        <span data-testid="content">Custom content</span>
      </FieldContent>
      <FieldTitle style={position(36)}>
        <span data-testid="title">Title</span>
        <span data-testid="explicit" style={{ fontSize: 21, fontWeight: 700 }}>Explicit text</span>
      </FieldTitle>
      <FieldDescription style={position(78)}>
        <span data-testid="description">Muted description</span>
      </FieldDescription>
      <FieldError style={feedbackStyle}>
        <span data-testid="error">Custom feedback</span>
      </FieldError>
      <FieldSeparator style={{ ...position(162), width: 180 }}>
        <span data-testid="separator">Section text</span>
      </FieldSeparator>
    </Field>
  </main>
}

createRoot(document.getElementById("root")!).render(<App />)