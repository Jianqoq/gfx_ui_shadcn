import React, { useLayoutEffect, useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { FieldError } from "./generated/components/field"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const profile = new URLSearchParams(location.search)
installDocumentTheme(profile.get("style") ?? "nova", profile.get("mode") ?? "light")

type Feedback = { errors: (string | null)[], children?: string, custom?: boolean, direction?: "ltr" | "rtl" }
declare global {
  interface Window {
    setFieldErrorFeedback: (next: Feedback) => void
  }
}

function App() {
  const [feedback, setFeedback] = useState<Feedback>({ errors: [] })
  useLayoutEffect(() => {
    window.setFieldErrorFeedback = next => flushSync(() => setFeedback(next))
  }, [])
  return <main dir={feedback.direction ?? "ltr"} style={{ position: "absolute", inset: 0, background: "var(--background)" }}>
    <div style={{ position: "absolute", left: 24, top: 24, width: 328 }}>
      <FieldError data-testid="feedback" errors={feedback.errors.map(message =>
        message === null ? undefined : { message })}>
        {feedback.custom ? <span>Custom feedback</span> : feedback.children}
      </FieldError>
    </div>
  </main>
}

createRoot(document.getElementById("root")!).render(<App />)
