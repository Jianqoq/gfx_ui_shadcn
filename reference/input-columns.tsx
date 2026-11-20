import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Input } from "./generated/components/input"
import { InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from "./generated/components/input-group"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")

function Scene() {
  const [size, setSize] = React.useState<number | undefined>(undefined)
  return <main style={{ display: "flex", flexDirection: "column", alignItems: "start", gap: 12, padding: 20 }}>
    <div style={{width: "fit-content"}}>
      <Input data-editor="standalone" aria-label="Name" defaultValue="Cash" size={size}/>
    </div>
    <div style={{width: "fit-content"}}>
      <InputGroup>
        <InputGroupInput data-editor="grouped" aria-label="Amount" defaultValue="Cash" size={size}/>
        <InputGroupAddon align="inline-end"><InputGroupText>USD</InputGroupText></InputGroupAddon>
      </InputGroup>
    </div>
    <div style={{width: 128}}>
      <Input data-editor="fixed" aria-label="Fixed width" placeholder="Fixed width" size={size}/>
    </div>
    <Button variant="outline" onClick={() => setSize(size === undefined ? 10 : undefined)}>Toggle columns</Button>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
