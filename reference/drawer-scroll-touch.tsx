import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Drawer, DrawerContent, DrawerTrigger } from "./generated/components/drawer"
import { ScrollArea, ScrollBar } from "./generated/components/scroll-area"
import cases from "../tests/fixtures/drawer-scroll-touch-cases.json"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const id = new URLSearchParams(location.search).get("case")
const scenario = cases.find(item => item.id === id)!
const content = "content" in scenario ? scenario.content! : [620, 620]
const rtl = "rtl" in scenario && scenario.rtl
const doc = document.documentElement
doc.classList.add("style-nova")
for (const [key, value] of Object.entries(THEMES.find(theme => theme.name === "neutral")!.cssVars!.light)) {
  doc.style.setProperty("--" + key, value)
}

function Fixture() {
  const scroll = React.useRef<HTMLDivElement>(null)
  return <main>
    <style>{":root * { transition-duration: 0s !important }"}</style>
    <Drawer swipeDirection={scenario.direction as "up" | "down" | "left" | "right"} showSwipeHandle>
      <DrawerTrigger data-testid="trigger" render={<Button />}>Open Drawer</DrawerTrigger>
      <DrawerContent data-testid="popup">
        <div style={{ display: "flex", flexDirection: "column", alignItems: "flex-start" }}>
          <Button data-testid="setup" onClick={() => {
            const viewport = scroll.current!.querySelector('[data-slot="scroll-area-viewport"]')!
            viewport.scrollTo((rtl ? -1 : 1) * scenario.offset[0], scenario.offset[1])
          }}>Set scroll position</Button>
          <ScrollArea ref={scroll} data-testid="area" dir={rtl ? "rtl" : "ltr"} style={{ width: 320, height: 240, flexShrink: 0 }}>
            <div style={{ width: content[0], height: content[1], background: "#96b1c6" }} />
            <ScrollBar orientation="horizontal" />
          </ScrollArea>
        </div>
      </DrawerContent>
    </Drawer>
  </main>
}
createRoot(document.getElementById("root")!).render(<Fixture />)
