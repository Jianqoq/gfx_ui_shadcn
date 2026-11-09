import React from "react"
import {createRoot} from "react-dom/client"
import {Badge} from "./generated/components/badge"
import {installDocumentTheme} from "./document-theme"
import cases from "../tests/fixtures/selection-ink-cases.json"
import "./generated/reference.css"
const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
createRoot(document.getElementById("root")!).render(
  <main style={{position:"absolute",inset:0,background:"var(--background)"}}>
    <style>{'::selection { background:rgb(0,105,202); } [data-selection-ink]::selection { color:var(--selection-ink); }'}</style>
    {cases.map((c,index)=><Badge key={c.id} variant="outline" style={{position:"absolute",left:24,top:24+index*40}}>
      <span data-testid={c.id} data-selection-ink={c.foreground ? "" : undefined} style={{color:`rgb(${c.ink.join(",")})`, "--selection-ink": c.foreground ? `rgba(${c.foreground.slice(0,3).join(",")},${c.foreground[3]/255})` : undefined} as React.CSSProperties}>{c.text}</span>
    </Badge>)}
  </main>
)
