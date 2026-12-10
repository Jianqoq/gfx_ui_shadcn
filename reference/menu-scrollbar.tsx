import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import { Button } from "./generated/components/button"
import { DropdownMenu, DropdownMenuTrigger, DropdownMenuContent, DropdownMenuItem } from "./generated/components/dropdown-menu"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const direction = query.get("dir") === "rtl" ? "rtl" : "ltr"
const count = query.get("length") === "short" ? 4 : 24
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")
document.documentElement.dir = direction

function Scene() {
  return <DirectionProvider direction={direction}>
    <main style={{ width: "100vw", height: "100vh", padding: 24, background: "var(--background)", color: "var(--foreground)" }}>
      <style>{":root * { animation-duration: 0s !important; transition-duration: 0s !important }"}</style>
      <DropdownMenu>
        <DropdownMenuTrigger data-testid="trigger" render={<Button variant="outline" style={{ width: 144 }}>Actions</Button>} />
        <DropdownMenuContent data-testid="menu">
          {Array.from({ length: count }, (_, row) => <DropdownMenuItem key={row} data-testid={`row-${row}`}>Option {row + 1}</DropdownMenuItem>)}
        </DropdownMenuContent>
      </DropdownMenu>
    </main>
  </DirectionProvider>
}

createRoot(document.getElementById("root")!).render(<Scene />)
