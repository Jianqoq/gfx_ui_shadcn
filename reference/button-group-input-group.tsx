import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { ButtonGroup } from "./generated/components/button-group"
import { InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from "./generated/components/input-group"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")
const orientation = query.get("orientation") === "vertical" ? "vertical" : "horizontal"

function Amount({ invalid = false }: { invalid?: boolean }) {
  return <InputGroup data-member="amount">
    <InputGroupInput data-input aria-label="Amount" defaultValue="Cash" aria-invalid={invalid || undefined}/>
    <InputGroupAddon data-addon align="inline-end"><InputGroupText>USD</InputGroupText></InputGroupAddon>
  </InputGroup>
}

function Action({ name }: { name: string }) {
  return <Button variant="outline" data-member={name}>{name}</Button>
}

function Scene() {
  return <main style={{ display: "flex", flexDirection: "column", alignItems: "start", gap: 12, padding: 20 }}>
    <ButtonGroup data-group="first" orientation={orientation} style={{width: 320}}><Amount/><Action name="Next"/></ButtonGroup>
    <ButtonGroup data-group="middle" orientation={orientation} style={{width: 320}}><Action name="Prev"/><Amount/><Action name="Next"/></ButtonGroup>
    <ButtonGroup data-group="last" orientation={orientation} style={{width: 320}}><Action name="Prev"/><Amount invalid/></ButtonGroup>
    <ButtonGroup data-group="single" orientation={orientation}><Amount/></ButtonGroup>
    <ButtonGroup data-group="intrinsic" orientation={orientation}><Action name="Prev"/><Amount/><Action name="Next"/></ButtonGroup>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
