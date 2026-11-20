import * as React from "react"
import { createRoot } from "react-dom/client"
import { Bubble, BubbleContent, BubbleGroup, BubbleReactions } from "./generated/components/bubble"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const cases = [
  { id: "group-top", Wrapper: BubbleGroup, side: "top", align: "start" },
  { id: "group-bottom", Wrapper: BubbleGroup, side: "bottom", align: "end" },
  { id: "content-top", Wrapper: BubbleContent, side: "top", align: "start" },
  { id: "content-bottom", Wrapper: BubbleContent, side: "bottom", align: "end" },
  { id: "custom-bottom", Wrapper: "div", side: "bottom", align: "end" },
] as const

function Scene() {
  const [phase, setPhase] = React.useState("default")
  React.useLayoutEffect(() => {
    const apply = (event: Event) => setPhase((event as CustomEvent<string>).detail)
    window.addEventListener("change-bubble-position", apply)
    return () => window.removeEventListener("change-bubble-position", apply)
  }, [])
  return (
    <main data-phase={phase} style={{ width: 460, display: "flex", flexDirection: "column", gap: 22, padding: 24 }}>
      {cases.map(({ id, Wrapper, side, align }) => (
        <section key={id} data-probe={id} style={{ display: "flex", flexDirection: "column", position: "relative", marginLeft: 28 }}>
          <Bubble data-shell style={{ width: 240, height: 76, marginLeft: 15, marginTop: 6 }}>
            <Wrapper data-wrapper style={{ position: phase === "positioned" ? "relative" : undefined, width: 122, height: 38, marginLeft: 25, marginTop: 15 }}>
              <BubbleReactions data-reaction side={side} align={align}>
                <span data-chip style={{ width: 14, height: 8, flexShrink: 0 }}></span>
              </BubbleReactions>
            </Wrapper>
          </Bubble>
        </section>
      ))}
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
