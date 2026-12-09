import { useLayoutEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import {
  Popover, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle, PopoverTrigger,
} from "./generated/components/popover"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const events: string[] = []

function Scene() {
  const [offset, setOffset] = useState(10)
  const [present, setPresent] = useState(!params.has("late"))
  useLayoutEffect(() => {
    Object.assign(window, { setAnchorOffset: setOffset, setAnchorPresent: setPresent, popoverClippingEvents: events })
  }, [])
  return (
    <Popover defaultOpen={params.has("late")}
      onOpenChange={(open, details) => events.push(`${open}:${details.reason}`)}
      onOpenChangeComplete={open => events.push(`complete:${open}`)}>
      <div data-testid="clip" style={{ position: "absolute", left: 100, top: 80,
        width: 176, height: 60, overflow: "hidden", border: "1px solid var(--border)" }}>
        {present && <PopoverTrigger data-testid="anchor" render={<Button variant="outline" />}
          style={{ position: "absolute", top: offset, left: 10 }}>Popover</PopoverTrigger>}
      </div>
      <PopoverContent data-testid="content">
        <PopoverHeader>
          <PopoverTitle>Dimensions</PopoverTitle>
          <PopoverDescription>Set the dimensions for the layer.</PopoverDescription>
        </PopoverHeader>
        <Button data-testid="action">Apply</Button>
      </PopoverContent>
    </Popover>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
