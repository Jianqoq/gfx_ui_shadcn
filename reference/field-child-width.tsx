import React, { useLayoutEffect, useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Checkbox } from "./generated/components/checkbox"
import { Field, FieldContent, FieldGroup } from "./generated/components/field"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const profile = new URLSearchParams(location.search)
installDocumentTheme(profile.get("style") ?? "nova", profile.get("mode") ?? "light")

type Layout = { width: number, explicit: number, checked: boolean }
declare global {
  interface Window {
    setFieldWidthLayout: (next: Layout) => void
  }
}

function App() {
  const [layout, update] = useState<Layout>({ width: 451, explicit: 42, checked: false })
  useLayoutEffect(() => {
    window.setFieldWidthLayout = next => flushSync(() => update(next))
  }, [])
  return <main style={{ position: "absolute", inset: 0, background: "var(--background)" }}>
    <FieldGroup data-testid="group" style={{ position: "absolute", left: 16, top: 16, width: layout.width, paddingLeft: 4 }}>
      <Field orientation="responsive" data-testid="responsive">
        <Checkbox data-testid="automatic" aria-label="Automatic" checked={layout.checked} style={{ transition: "none" }} />
        <Checkbox data-testid="explicit" aria-label="Explicit" style={{ width: layout.explicit, transition: "none" }} />
        <div data-testid="wrapper" style={{ display: "flex", height: 16 }}>
          <Checkbox data-testid="nested" aria-label="Nested" defaultChecked style={{ transition: "none" }} />
        </div>
      </Field>
      <Field data-testid="vertical">
        <Checkbox data-testid="vertical-default" aria-label="Vertical" style={{ transition: "none" }} />
      </Field>
      <Field orientation="horizontal" data-testid="horizontal">
        <Checkbox data-testid="horizontal-default" aria-label="Horizontal" style={{ transition: "none" }} />
        <FieldContent data-testid="horizontal-content" style={{ height: 40 }} />
      </Field>
    </FieldGroup>
  </main>
}

createRoot(document.getElementById("root")!).render(<App />)
