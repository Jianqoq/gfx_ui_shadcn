import * as React from "react"
import { createRoot } from "react-dom/client"
import { Card, CardDescription, CardHeader, CardTitle } from "./generated/components/card"
import { installDocumentTheme } from "./document-theme"
import cases from "../tests/fixtures/card-font-fallback-cases.json"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const mode = query.get("mode") ?? "light"
const sample = cases.find(value => value.id === query.get("case"))
if (!sample) throw new Error("A Card font sample must be selected")

installDocumentTheme(style, mode)
document.documentElement.lang = sample.lang
document.documentElement.dir = sample.direction
document.body.style.backgroundColor = "var(--background)"

createRoot(document.getElementById("root")!).render(
  <main style={{ padding: 24 }}>
    <Card data-testid="card">
      <CardHeader data-testid="header">
        <CardTitle data-testid="title">{sample.text}</CardTitle>
        <CardDescription data-testid="description">{sample.text}</CardDescription>
      </CardHeader>
    </Card>
  </main>,
)
