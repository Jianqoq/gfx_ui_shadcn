import { useEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import { SelectSeparator } from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

type Orientation = "horizontal" | "vertical"
const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const mode = query.get("mode") === "dark" ? "dark" : "light"
const theme = THEMES.find(theme => theme.name === "neutral")!.cssVars[mode]
const tokens = Object.fromEntries(Object.entries(theme).map(([key, value]) => ["--" + key, value]))
if (mode === "dark") document.documentElement.classList.add("dark")

function Scene() {
  const [orientation, setOrientation] = useState<Orientation>("vertical")
  const [aria, setAria] = useState<Orientation>()
  const [marker, setMarker] = useState<string | null>(null)
  const [customSize, setCustomSize] = useState(false)
  const [pointer, setPointer] = useState(false)
  const [rootClicks, setRootClicks] = useState(0)
  const [stageClicks, setStageClicks] = useState(0)
  useEffect(() => {
    function dispatch(event: Event) {
      switch ((event as CustomEvent<string>).detail) {
        case "horizontal": setOrientation("horizontal"); break
        case "marker": setMarker("diagonal"); break
        case "aria": setAria("vertical"); break
        case "reset-marker": setMarker(null); break
        case "resize": setCustomSize(true); break
        case "enable-pointer": setPointer(true); break
        case "reset":
          setOrientation("vertical")
          setAria(undefined)
          setCustomSize(false)
          setPointer(false)
          break
      }
    }
    window.addEventListener("select-separator-command", dispatch)
    return () => window.removeEventListener("select-separator-command", dispatch)
  }, [])
  return <main className={style} style={{ ...tokens, padding: "36px", minHeight: "100vh", background: "var(--background)" }}>
    <div data-testid="stage" onClick={() => setStageClicks(count => count + 1)}
      style={{ display: "flex", flexDirection: "column", width: 260, padding: 4 }}>
      <div style={{ height: 12 }} />
      <SelectSeparator data-testid="stock" />
      <div style={{ height: 10 }} />
      <SelectSeparator
        orientation={orientation}
        {...(aria ? { "aria-orientation": aria } : {})}
        {...(marker === null ? {} : { "data-orientation": marker })}
        onClick={event => {
          event.stopPropagation()
          setRootClicks(count => count + 1)
        }}
        render={(props, state) => <section {...props}
          data-testid="rule" data-author="caller" data-state={state.orientation}
          style={{ position: "relative", ...(customSize ? { width: 120, height: 3 } : {}),
            ...(pointer ? { pointerEvents: "auto" as const } : {}) }}
        />}
      >
        <span data-testid="mark" aria-hidden style={{ position: "absolute", width: 2, height: 2, left: 6, top: 0, background: "var(--foreground)" }} />
      </SelectSeparator>
      <div style={{ height: 12 }} />
    </div>
    <output hidden data-testid="events">{JSON.stringify({ rootClicks, stageClicks })}</output>
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
