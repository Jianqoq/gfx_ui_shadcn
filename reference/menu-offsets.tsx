import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger, DropdownMenuSub, DropdownMenuSubTrigger, DropdownMenuSubContent } from "./generated/components/dropdown-menu"
import { ContextMenu, ContextMenuContent, ContextMenuTrigger } from "./generated/components/context-menu"
import { Menubar, MenubarMenu, MenubarTrigger, MenubarContent } from "./generated/components/menubar"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

type Offset = Extract<NonNullable<React.ComponentProps<typeof DropdownMenuContent>["sideOffset"]>, Function>
type OffsetData = Parameters<Offset>[0]
const query = new URLSearchParams(location.search)
const kind = query.get("kind")
const direction = query.get("dir") === "rtl" ? "rtl" : "ltr"
installDocumentTheme("nova", "light")
document.documentElement.dir = direction
const traces = new Map<string, OffsetData & { axis: "side" | "align", phase: number, value: number }>()
const baseOffset = { top: 4, bottom: 7, left: 9, right: 5, "inline-start": 9, "inline-end": 5 }

function Scene() {
  const [phase, setPhase] = React.useState(0)
  React.useLayoutEffect(() => {
    Object.assign(window, { setMenuOffsetPhase: setPhase, menuOffsetTrace: traces })
  }, [])
  const measure = (axis: "side" | "align"): Offset => data => {
    const value = axis === "side"
      ? baseOffset[data.side] + data.positioner.height / 8 + phase
      : data.positioner.width / 16 + (data.align === "end" ? 2 : 4)
    const reading = { ...data, axis, phase, value }
    traces.set(JSON.stringify(reading), reading)
    return value
  }
  const offsetProps = {
    side: kind === "context" || kind === "submenu" ? "right" as const : "bottom" as const,
    align: "start" as const,
    sideOffset: measure("side"), alignOffset: measure("align"),
    style: { width: 144, animation: "none", transition: "none" },
  }
  const box: React.CSSProperties = { position: "absolute", left: 136, top: 170, width: 144, height: 28 }
  const content = <div data-testid="offset-body" style={{ height: [40, 242, 22][phase] }}>Offset menu</div>
  return <DirectionProvider direction={direction}>
    <main data-phase={phase}>
      {kind === "context"
        ? <ContextMenu>
            <ContextMenuTrigger data-testid="open-menu" style={box}>Context region</ContextMenuTrigger>
            <ContextMenuContent data-testid="measured-menu" {...offsetProps}>{content}</ContextMenuContent>
          </ContextMenu>
        : kind === "menubar"
          ? <Menubar style={{ position: "absolute", left: 136, top: 170, padding: 0, height: 28 }}>
              <MenubarMenu>
                <MenubarTrigger data-testid="open-menu" style={{ width: 144, height: 28 }}>File</MenubarTrigger>
                <MenubarContent data-testid="measured-menu" {...offsetProps}>{content}</MenubarContent>
              </MenubarMenu>
            </Menubar>
          : <DropdownMenu>
              <DropdownMenuTrigger data-testid="open-menu" style={box}>Actions</DropdownMenuTrigger>
              {kind === "submenu"
                ? <DropdownMenuContent style={{ width: 144, animation: "none", transition: "none" }}>
                    <DropdownMenuSub>
                      <DropdownMenuSubTrigger data-testid="open-child">More</DropdownMenuSubTrigger>
                      <DropdownMenuSubContent data-testid="measured-menu" {...offsetProps}>{content}</DropdownMenuSubContent>
                    </DropdownMenuSub>
                  </DropdownMenuContent>
                : <DropdownMenuContent data-testid="measured-menu" {...offsetProps}>{content}</DropdownMenuContent>}
            </DropdownMenu>}
    </main>
  </DirectionProvider>
}

createRoot(document.getElementById("root")!).render(<Scene />)
