import { useEffect, useRef, useState } from "react"
import { createRoot } from "react-dom/client"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const mode = query.get("mode") === "dark" ? "dark" : "light"
const aligned = query.get("align") !== "false"
const theme = THEMES.find(theme => theme.name === "neutral")!.cssVars[mode]
const tokens = Object.fromEntries(Object.entries(theme).map(([key, value]) => ["--" + key, value]))
if (mode === "dark") document.documentElement.classList.add("dark")

function Scene() {
  const returnFocus = useRef<HTMLButtonElement>(null)
  const wheelCount = useRef(0)
  const [top, setTop] = useState(92)
  const [author, setAuthor] = useState("caller")
  useEffect(() => {
    const flip = () => setTop(286)
    const rename = () => setAuthor("updated")
    document.addEventListener("select-popup-flip", flip)
    document.addEventListener("select-popup-rename", rename)
    return () => {
      document.removeEventListener("select-popup-flip", flip)
      document.removeEventListener("select-popup-rename", rename)
    }
  }, [])
  return <main className={style} style={{ ...tokens, minHeight: "100vh", background: "var(--background)" }}>
    <button data-testid="after" ref={returnFocus} style={{ position: "absolute", left: 440, top: 36 }}>Return focus</button>
    <div style={{ position: "absolute", top, left: 36 }}>
      <Select defaultValue="0" modal={false}>
        <SelectTrigger data-testid="trigger" style={{ width: 192 }}><SelectValue /></SelectTrigger>
        <SelectContent alignItemWithTrigger={aligned} finalFocus={returnFocus}
          style={{ borderRadius: 12 }}
          onWheel={event => event.currentTarget.dataset.wheels = String(++wheelCount.current)}
          render={(props, state) => <section {...props} data-testid="popup" data-author={author}
            data-render-state={JSON.stringify(state)}>
            {props.children}
            <span data-testid="mark" aria-hidden style={{ position: "absolute", right: 10, top: 40, width: 6, height: 4,
              background: "var(--foreground)", pointerEvents: "none" }} />
          </section>}
        >
          {Array.from({ length: 36 }, (_, index) => <SelectItem key={index} value={String(index)}>
            {String(index).padStart(2, "0")}
          </SelectItem>)}
        </SelectContent>
      </Select>
    </div>
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
