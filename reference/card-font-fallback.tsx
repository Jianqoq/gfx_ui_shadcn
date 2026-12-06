import * as React from "react"
import { createRoot } from "react-dom/client"
import { Card, CardDescription, CardHeader, CardTitle } from "./generated/components/card"
import { installDocumentTheme } from "./document-theme"
import cases from "../tests/fixtures/card-font-fallback-cases.json"
import inlineLanguages from "../tests/fixtures/card-inline-languages.json"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const mode = query.get("mode") ?? "light"
const inline = query.get("case") === "inline-languages"
const sample = inline
  ? { lang: "en-US", direction: "ltr", text: "" }
  : cases.find(value => value.id === query.get("case"))
if (!sample) throw new Error("A Card font sample must be selected")
const content = inline
  ? inlineLanguages.map((run, id) => <span key={id} data-run={id} lang={run.locale}>{run.text}</span>)
  : sample.text

installDocumentTheme(style, mode)
document.documentElement.lang = sample.lang
document.documentElement.dir = sample.direction
document.body.style.backgroundColor = "var(--background)"

createRoot(document.getElementById("root")!).render(
  <main style={{ padding: 24 }}>
    <Card data-testid="card">
      <CardHeader data-testid="header">
        <CardTitle data-testid="title">{content}</CardTitle>
        <CardDescription data-testid="description">{content}</CardDescription>
      </CardHeader>
    </Card>
  </main>,
)
