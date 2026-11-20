import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import { Tooltip, TooltipProvider, TooltipContent, TooltipTrigger } from "./generated/components/tooltip"
import { Popover, PopoverContent, PopoverTrigger } from "./generated/components/popover"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

type OffsetData = Parameters<Extract<NonNullable<React.ComponentProps<typeof TooltipContent>["sideOffset"]>, Function>>[0]
type Side = OffsetData["side"]
const query = new URLSearchParams(location.search)
const kind = query.get("kind")
const direction = query.get("dir") === "rtl" ? "rtl" : "ltr"
const side = (query.get("side") ?? "top") as Side
const align = query.get("align") === "center" ? "center" : "start"
const trace: Record<string, { axis: string, data: OffsetData, value: number }> = {}
const resistance: Record<Side, number> = {
  top: 2, bottom: 8, left: -3, right: 11, "inline-start": 4, "inline-end": 10,
}

function offsets(axis: "side" | "align", data: OffsetData) {
  const vertical = data.side === "top" || data.side === "bottom"
  const value = axis === "side"
    ? resistance[data.side] + (vertical ? data.anchor.height : data.anchor.width) / 4
    : (vertical ? data.positioner.width : data.positioner.height) / 8 + (data.align === "end" ? -3 : 2)
  const reading = { axis, data, value }
  trace[JSON.stringify(reading)] = reading
  return value
}

function Scene() {
  const [phase, setPhase] = React.useState(0)
  React.useLayoutEffect(() => {
    const vars = THEMES.find(theme => theme.name === "neutral")!.cssVars!.light
    for (const [key, value] of Object.entries(vars)) {
      document.body.style.setProperty("--" + key, String(value))
    }
    document.body.className = "style-nova"
    document.documentElement.dir = direction
    Object.assign(window, { setOffsetPhase: setPhase, offsetTrace: trace })
  }, [])
  const triggerStyle: React.CSSProperties = {
    position: "absolute",
    top: phase === 0 ? 102 : phase === 1 ? 7 : 191,
    left: phase === 0 ? 145 : phase === 1 ? 7 : 274,
    width: phase === 2 ? 45 : 50,
    height: phase === 2 ? 35 : 30,
    background: "var(--secondary)",
  }
  const placement = {
    side, align,
    sideOffset: (data: OffsetData) => offsets("side", data),
    alignOffset: (data: OffsetData) => offsets("align", data),
    style: { width: phase === 2 ? 152 : 128, minHeight: 42, animation: "none", transition: "none" },
  }
  return <DirectionProvider direction={direction}>
    <main data-phase={phase}>
      {kind === "tooltip" ? <TooltipProvider delay={0}>
        <Tooltip>
          <TooltipTrigger data-testid="offset-trigger" style={triggerStyle}>Open</TooltipTrigger>
          <TooltipContent data-testid="offset-popup" {...placement}>Offset callback</TooltipContent>
        </Tooltip>
      </TooltipProvider> : <Popover>
        <PopoverTrigger data-testid="offset-trigger" style={triggerStyle}>Open</PopoverTrigger>
        <PopoverContent data-testid="offset-popup" {...placement}>Offset callback</PopoverContent>
      </Popover>}
    </main>
  </DirectionProvider>
}

createRoot(document.getElementById("root")!).render(<Scene />)
