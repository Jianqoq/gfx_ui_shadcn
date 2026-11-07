import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import {
  Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader,
  DrawerTitle, DrawerTrigger,
} from "./generated/components/drawer"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
const mode = params.get("mode") ?? "light"
const scene = params.get("scene") ?? "down"
const direction = scene === "up" || scene === "left" || scene === "right" ? scene : "down"
const modal = scene === "right" ? false : scene === "trap" ? "trap-focus" : true
const inset = scene === "up" ? 10 : 0
const points = scene === "snap" ? [0.28, 0.56, 1] : undefined
const doc = document.documentElement
doc.classList.add("style-" + style)
if (mode === "dark") doc.classList.add("dark")
for (const [key, value] of Object.entries(THEMES.find(value => value.name === "neutral")!.cssVars![mode])) {
  doc.style.setProperty("--" + key, value)
}

function Parts({ nested = false }: { nested?: boolean }) {
  const prefix = nested ? "nested-" : ""
  return <>
    <DrawerHeader data-testid={prefix + "header"}>
      <DrawerTitle data-testid={prefix + "title"}>{nested ? "Session details" : "Replay settings"}</DrawerTitle>
      <DrawerDescription data-testid={prefix + "description"}>{nested ? "Review the selected session." : "Choose settings for this run."}</DrawerDescription>
    </DrawerHeader>
    <div data-testid={prefix + "body"} style={{ boxSizing: "border-box", height: nested ? 182 : 104, flexShrink: 0, padding: 16 }}>
      {scene === "nested" && !nested && <Drawer swipeDirection="down" showSwipeHandle>
        <DrawerTrigger data-testid="nested-trigger" render={<Button variant="outline" />}>Session details</DrawerTrigger>
        <DrawerContent data-testid="nested-popup"><Parts nested /></DrawerContent>
      </Drawer>}
    </div>
    <DrawerFooter data-testid={prefix + "footer"}>
      <DrawerClose data-testid={prefix + "close"} render={<Button variant="outline" />}>Done</DrawerClose>
    </DrawerFooter>
  </>
}

function Scene() {
  const [open, setOpen] = React.useState(false)
  const [actions, setActions] = React.useState(0)
  const [snap, setSnap] = React.useState<number | string | null>(points?.[0] ?? null)
  const [reasons, setReasons] = React.useState<string[]>([])
  const veto = React.useRef(false)
  React.useLayoutEffect(() => { Object.assign(window, { drawerVeto: (value: boolean) => { veto.current = value } }) }, [])
  return <main style={{ width: "100%", minHeight: "100vh", display: "flex", alignItems: "flex-start", gap: 8, padding: 24,
    background: "var(--background)", color: "var(--foreground)" }}>
    <style>{":root * { transition-duration: 0s !important }"}</style>
    <Drawer open={open} swipeDirection={direction} modal={modal} showSwipeHandle={scene !== "trap"}
      snapPoints={points} snapPoint={points ? snap : undefined} snapToSequentialPoints
      onSnapPointChange={setSnap} onOpenChange={(next, event) => {
        setReasons(reasons => [...reasons, event.reason])
        if (event.reason === "swipe" && veto.current) event.cancel()
        else setOpen(next)
      }}>
      <DrawerTrigger data-testid="trigger" render={<Button />}>Replay settings</DrawerTrigger>
      <DrawerContent data-testid="popup" style={{ "--drawer-inset": inset + "px" } as React.CSSProperties}><Parts /></DrawerContent>
    </Drawer>
    <Button data-testid="outside" variant="outline" onClick={() => setActions(n => n + 1)}>Outside action</Button>
    <output hidden data-testid="values">{JSON.stringify({ open, snap, actions, reasons })}</output>
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
