import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import { Button } from "./generated/components/button"
import {
  ContextMenu, ContextMenuCheckboxItem, ContextMenuContent, ContextMenuGroup, ContextMenuItem,
  ContextMenuLabel, ContextMenuPortal, ContextMenuRadioGroup, ContextMenuRadioItem,
  ContextMenuSeparator, ContextMenuShortcut, ContextMenuSub, ContextMenuSubContent,
  ContextMenuSubTrigger, ContextMenuTrigger,
} from "./generated/components/context-menu"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const direction = params.get("direction") === "rtl" ? "rtl" : "ltr"
const events: string[] = []
Object.assign(window, { contextMenuEvents: events })

const box = (left: number, top: number, width: number, height: number) => ({
  position: "absolute" as const, left, top, width, height,
  display: "flex", alignItems: "center", justifyContent: "center",
  border: "1px solid var(--border)", borderRadius: 8,
  color: "var(--foreground)", background: "var(--card)",
  fontSize: 14, lineHeight: "20px",
})

function Scene() {
  const [disabled, setDisabled] = React.useState(false)
  React.useEffect(() => { Object.assign(window, { disableContextMenu: setDisabled }) }, [])
  return (
    <DirectionProvider direction={direction}>
      <main style={{ position: "relative", width: 640, height: 420, background: "var(--background)" }}>
        <Button data-testid="outside" variant="outline"
          style={{ position: "absolute", left: 24, top: 244 }}
          onClick={() => events.push("outside")}>Outside</Button>
        <ContextMenu disabled={disabled}
          onOpenChange={(open, event) => events.push("root:" + open + ":" + event.reason)}>
          <ContextMenuTrigger data-testid="zone" tabIndex={0} style={box(24, 24, 336, 180)}>
            <button data-testid="zone-content" tabIndex={-1} type="button"
              style={{ padding: 0, border: 0, background: "transparent", color: "inherit", font: "inherit" }}
              onClick={() => events.push("child")}>Context actions</button>
          </ContextMenuTrigger>
          <ContextMenuTrigger data-testid="edge" tabIndex={0} style={box(520, 332, 96, 64)}>
            Edge
          </ContextMenuTrigger>
          <ContextMenuPortal>
            <ContextMenuContent data-testid="menu">
              <ContextMenuGroup>
                <ContextMenuLabel data-testid="label">Editing</ContextMenuLabel>
                <ContextMenuItem data-testid="copy" onClick={() => events.push("copy")}>
                  Copy<ContextMenuShortcut data-testid="shortcut">Ctrl+C</ContextMenuShortcut>
                </ContextMenuItem>
                <ContextMenuItem data-testid="disabled" disabled inset onClick={() => events.push("disabled")}>
                  Rename
                </ContextMenuItem>
                <ContextMenuItem data-testid="delete" variant="destructive" onClick={() => events.push("delete")}>
                  Delete
                </ContextMenuItem>
              </ContextMenuGroup>
              <ContextMenuSeparator data-testid="separator" />
              <ContextMenuCheckboxItem data-testid="grid" defaultChecked
                onCheckedChange={(value) => events.push("grid:" + value)}>Show grid</ContextMenuCheckboxItem>
              <ContextMenuRadioGroup defaultValue="recent" onValueChange={(value) => events.push("sort:" + value)}>
                <ContextMenuRadioItem data-testid="recent" value="recent">Recent</ContextMenuRadioItem>
                <ContextMenuRadioItem data-testid="alphabetical" value="alphabetical">Alphabetical</ContextMenuRadioItem>
              </ContextMenuRadioGroup>
              <ContextMenuSub onOpenChange={(open, event) => events.push("sub:" + open + ":" + event.reason)}>
                <ContextMenuSubTrigger data-testid="more">More</ContextMenuSubTrigger>
                <ContextMenuSubContent data-testid="submenu">
                  <ContextMenuItem data-testid="export" onClick={() => events.push("export")}>Export</ContextMenuItem>
                  <ContextMenuItem data-testid="archive" onClick={() => events.push("archive")}>Archive</ContextMenuItem>
                </ContextMenuSubContent>
              </ContextMenuSub>
            </ContextMenuContent>
          </ContextMenuPortal>
        </ContextMenu>
      </main>
    </DirectionProvider>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
