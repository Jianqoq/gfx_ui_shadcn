import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import { Button } from "./generated/components/button"
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuPortal,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "./generated/components/dropdown-menu"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const direction = params.get("direction") === "rtl" ? "rtl" : "ltr"
const events: string[] = []
Object.assign(window, { menuEvents: events })

function Scene() {
  return (
    <DirectionProvider direction={direction}>
      <main
        dir={direction}
        style={{ width: 640, height: 420, padding: 24, background: "var(--background)", color: "var(--foreground)" }}
      >
        <div style={{ display: "flex", flexDirection: "row", alignItems: "center", gap: 16 }}>
          <DropdownMenu
            modal={params.get("modal") !== "false"}
            onOpenChange={(open, event) => events.push("root:" + open + ":" + event.reason)}
          >
            <DropdownMenuTrigger data-testid="trigger" render={<Button variant="outline">Actions</Button>} />
            <DropdownMenuPortal>
              <DropdownMenuContent data-testid="menu">
                <DropdownMenuGroup>
                  <DropdownMenuLabel data-testid="group-label">Editing</DropdownMenuLabel>
                  <DropdownMenuItem data-testid="copy" onClick={() => events.push("copy")}>
                    Copy<DropdownMenuShortcut data-testid="shortcut">Ctrl+C</DropdownMenuShortcut>
                  </DropdownMenuItem>
                  <DropdownMenuItem data-testid="disabled" disabled inset onClick={() => events.push("disabled")}>
                    Rename
                  </DropdownMenuItem>
                  <DropdownMenuItem data-testid="delete" variant="destructive" onClick={() => events.push("delete")}>
                    Delete
                  </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator data-testid="separator" />
                <DropdownMenuCheckboxItem data-testid="grid" defaultChecked onCheckedChange={(checked) => events.push("grid:" + checked)}>
                  Show grid
                </DropdownMenuCheckboxItem>
                <DropdownMenuRadioGroup defaultValue="recent" onValueChange={(value) => events.push("order:" + value)}>
                  <DropdownMenuRadioItem data-testid="recent" value="recent">Recent</DropdownMenuRadioItem>
                  <DropdownMenuRadioItem data-testid="alphabetical" value="alphabetical">Alphabetical</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
                <DropdownMenuSub onOpenChange={(open, event) => events.push("sub:" + open + ":" + event.reason)}>
                  <DropdownMenuSubTrigger data-testid="more">More</DropdownMenuSubTrigger>
                  <DropdownMenuSubContent data-testid="submenu">
                    <DropdownMenuItem data-testid="export" onClick={() => events.push("export")}>Export</DropdownMenuItem>
                    <DropdownMenuItem data-testid="archive" onClick={() => events.push("archive")}>Archive</DropdownMenuItem>
                  </DropdownMenuSubContent>
                </DropdownMenuSub>
              </DropdownMenuContent>
            </DropdownMenuPortal>
          </DropdownMenu>
          <Button data-testid="outside" variant="outline" onClick={() => events.push("outside")}>Outside</Button>
        </div>
      </main>
    </DirectionProvider>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
