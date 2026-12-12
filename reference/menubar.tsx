import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import { Button } from "./generated/components/button"
import {
  Menubar, MenubarCheckboxItem, MenubarContent, MenubarGroup, MenubarItem,
  MenubarLabel, MenubarMenu, MenubarRadioGroup, MenubarRadioItem, MenubarSeparator,
  MenubarShortcut, MenubarSub, MenubarSubContent, MenubarSubTrigger, MenubarTrigger,
} from "./generated/components/menubar"
import { installDocumentTheme } from "./document-theme"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"
import "./generated/menubar-glass.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const direction = params.get("direction") === "rtl" ? "rtl" : "ltr"
const orientation = params.get("orientation") === "vertical" ? "vertical" : "horizontal"
const modal = params.get("modal") !== "false"
const loopFocus = params.get("loop") !== "false"
const glass = params.get("glass") === "true"
const inverted = params.get("inverted") === "true"
const actions = params.has("actions")
// The pinned installer adds a dark class to each popup, including portaled submenus.
// This fixture's light/dark variables are otherwise installed inline at document scope.
const dark = THEMES.find(theme => theme.name === "neutral")!.cssVars.dark
const popupPalette = inverted ? {
  className: "dark",
  style: Object.fromEntries(Object.entries(dark).map(([name, value]) => ["--" + name, value])) as React.CSSProperties,
} : {}
document.documentElement.toggleAttribute("data-menu-glass", glass)
const events: string[] = []
Object.assign(window, { menubarEvents: events })
const change = (menu: string) => (open: boolean, event: { reason: string }) => {
  events.push(menu + ":" + open + ":" + event.reason)
}

function Scene() {
  const [disabled, setDisabled] = React.useState(false)
  const [grid, setGrid] = React.useState(false)
  const [mode, setMode] = React.useState("compact")
  const [editLabel, setEditLabel] = React.useState("Edit")
  React.useEffect(() => { Object.assign(window, { disableMenubar: setDisabled }) }, [])
  return (
    <DirectionProvider direction={direction}>
      <div style={{ position: "absolute", inset: 0, background: "var(--background)" }}>
        {glass && [
          [36, "rgb(58 100 228)"],
          [112, "rgb(240 120 55)"],
        ].map(([left, background]) => (
          <div key={left} style={{ position: "absolute", left, top: 98, width: 76, height: 132, background: String(background) }} />
        ))}
        <Button variant="outline" data-testid="before" style={{ position: "absolute", left: 24, top: 12 }}
          onClick={() => events.push("before")}>Before</Button>
        <Menubar data-testid="bar" aria-label="Workspace" orientation={orientation} modal={modal}
          loopFocus={loopFocus} disabled={disabled}
          style={{ position: "absolute", left: 24, top: 68, ...(orientation === "vertical"
            ? { height: "auto", flexDirection: "column", alignItems: "stretch" } : {}) }}>
          <MenubarMenu onOpenChange={change("file")}>
            <MenubarTrigger data-testid="file" {...actions && {
              onKeyDown: (event: React.KeyboardEvent) => {
                if (event.key === "ArrowDown") events.push("author:key")
              },
              onMouseDown: () => events.push("author:down"),
              onClick: () => events.push("author:click"),
            }}>File</MenubarTrigger>
            <MenubarContent data-testid="file-menu" {...popupPalette}>
              <MenubarGroup data-testid="file-group" aria-labelledby="editing-label">
                <MenubarLabel id="editing-label" data-testid="editing">Editing</MenubarLabel>
                <MenubarItem data-testid="open" onClick={() => events.push("open")}>
                  Open <MenubarShortcut data-testid="shortcut">Ctrl+O</MenubarShortcut>
                </MenubarItem>
                <MenubarItem data-testid="rename" disabled inset>Rename</MenubarItem>
                <MenubarItem data-testid="delete" variant="destructive" onClick={() => events.push("delete")}>Delete</MenubarItem>
              </MenubarGroup>
              <MenubarSeparator data-testid="file-separator" />
              <MenubarSub onOpenChange={change("export")}>
                <MenubarSubTrigger data-testid="more">Export</MenubarSubTrigger>
                <MenubarSubContent data-testid="export-menu" {...popupPalette}>
                  <MenubarItem data-testid="csv" onClick={() => events.push("csv")}>CSV</MenubarItem>
                  <MenubarItem data-testid="json" onClick={() => events.push("json")}>JSON</MenubarItem>
                </MenubarSubContent>
              </MenubarSub>
            </MenubarContent>
          </MenubarMenu>
          <MenubarMenu onOpenChange={change("edit")}>
            <MenubarTrigger data-testid="edit" onFocus={actions ? () => setEditLabel("Updated") : undefined}>
              {editLabel}
            </MenubarTrigger>
            <MenubarContent data-testid="edit-menu" {...popupPalette}>
              <MenubarCheckboxItem data-testid="grid" checked={grid}
                onCheckedChange={(value) => { setGrid(value); events.push("grid:" + value) }}>Grid</MenubarCheckboxItem>
              <MenubarSeparator data-testid="edit-separator" />
              <MenubarRadioGroup value={mode}
                onValueChange={(value) => { setMode(value); events.push("mode:" + value) }}>
                <MenubarRadioItem data-testid="compact" value="compact">Compact</MenubarRadioItem>
                <MenubarRadioItem data-testid="spacious" value="spacious">Spacious</MenubarRadioItem>
              </MenubarRadioGroup>
            </MenubarContent>
          </MenubarMenu>
          <MenubarMenu onOpenChange={change("view")}>
            <MenubarTrigger data-testid="view" disabled>View</MenubarTrigger>
            <MenubarContent data-testid="view-menu" {...popupPalette}><MenubarItem>Hidden</MenubarItem></MenubarContent>
          </MenubarMenu>
          <MenubarMenu onOpenChange={change("help")}>
            <MenubarTrigger data-testid="help">Help</MenubarTrigger>
            <MenubarContent data-testid="help-menu" {...popupPalette}>
              <MenubarItem data-testid="about" onClick={() => events.push("about")}>About</MenubarItem>
              <MenubarItem data-testid="licenses" onClick={() => events.push("licenses")}>Licenses</MenubarItem>
            </MenubarContent>
          </MenubarMenu>
        </Menubar>
        <Button variant="outline" data-testid="after" style={{ position: "absolute", left: 330, top: 68 }}
          onClick={() => events.push("after")}>After</Button>
      </div>
    </DirectionProvider>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
