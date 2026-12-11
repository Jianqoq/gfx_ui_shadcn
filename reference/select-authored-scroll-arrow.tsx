import { Select as Primitive } from "@base-ui/react/select"
import type { BaseUIEvent } from "@base-ui/react/types"
import { createRoot } from "react-dom/client"
import {
  Select, SelectItem, SelectScrollUpButton, SelectScrollDownButton, SelectTrigger, SelectValue,
} from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const mode = query.get("mode") === "dark" ? "dark" : "light"
const aligned = query.get("align") !== "false"
const theme = THEMES.find(theme => theme.name === "neutral")!.cssVars[mode]
const tokens = Object.fromEntries(Object.entries(theme).map(([key, value]) => ["--" + key, value]))
if (mode === "dark") document.documentElement.classList.add("dark")

const counts = { up: 0, down: 0, leaveUp: 0, leaveDown: 0 }
const arrowPolicy = { move: false, leave: false, dom: false }
function moved(event: BaseUIEvent<React.MouseEvent>, key: "up" | "down") {
  if (event.movementX || event.movementY) counts[key]++
  if (arrowPolicy.dom) event.preventDefault()
  if (arrowPolicy.move) event.preventBaseUIHandler()
}
function left(event: BaseUIEvent<React.MouseEvent>, key: "leaveUp" | "leaveDown") {
  counts[key]++
  if (arrowPolicy.leave) event.preventBaseUIHandler()
}
Object.assign(window, { arrowCounts: counts, arrowPolicy })

function Scene() {
  return <main className={style} style={{ ...tokens, minHeight: "100vh", background: "var(--background)" }}>
    <div style={{ position: "absolute", top: 92, left: 36 }}>
      <Select defaultValue="0">
        <SelectTrigger data-testid="trigger" style={{ width: 192 }}><SelectValue /></SelectTrigger>
        <Primitive.Portal>
          <Primitive.Positioner side="bottom" align="center" sideOffset={4} alignItemWithTrigger={aligned} className="isolate z-50">
            <Primitive.Popup data-testid="popup" data-slot="select-content" data-align-trigger={aligned}
              className="cn-select-content cn-select-content-logical cn-menu-target cn-menu-translucent relative isolate z-50 max-h-(--available-height) w-(--anchor-width) origin-(--transform-origin) overflow-x-hidden overflow-y-auto data-[align-trigger=true]:animate-none">
              <SelectScrollUpButton keepMounted onMouseMove={event => moved(event, "up")} onMouseLeave={event => left(event, "leaveUp")}
                render={(props, state) => <section {...props} data-testid="up" data-author="caller"
                  data-state={state.visible} style={{ ...props.style, boxSizing: "border-box", height: 28 }}>
                  <span aria-hidden style={{ width: 6, height: 4, background: "var(--foreground)" }} />
                </section>} />
              <Primitive.List>
                {Array.from({ length: 48 }, (_, index) => <SelectItem key={index} value={String(index)}>
                  {String(index).padStart(2, "0")}
                </SelectItem>)}
              </Primitive.List>
              <SelectScrollDownButton onMouseMove={event => moved(event, "down")} onMouseLeave={event => left(event, "leaveDown")}
                render={(props, state) => <section {...props} data-testid="down" data-author="caller"
                  data-state={state.visible} style={{ ...props.style, boxSizing: "border-box", height: 42 }}>
                  <span aria-hidden style={{ width: 6, height: 4, background: "var(--foreground)" }} />
                </section>} />
            </Primitive.Popup>
          </Primitive.Positioner>
        </Primitive.Portal>
      </Select>
    </div>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
