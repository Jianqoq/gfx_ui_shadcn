import * as React from "react"
import { createRoot } from "react-dom/client"
import { Bubble, BubbleContent, BubbleGroup, BubbleReactions } from "./generated/components/bubble"
import { DirectionProvider } from "./generated/components/direction"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const options = new URLSearchParams(location.search)
installDocumentTheme(options.get("style") ?? "nova", options.get("mode") ?? "light")
const cases = [
  { id: "start-top", align: "start", side: "top", reactions: "start", text: "plain" },
  { id: "end-bottom", align: "end", side: "bottom", reactions: "end", text: "plain" },
  { id: "anchor", align: "end", side: "bottom", reactions: "start", text: "link" },
  { id: "button", align: "end", side: "top", reactions: "end", text: "button" },
  { id: "nested-ltr", align: "end", side: "top", reactions: "start", text: "plain", local: "ltr" },
  { id: "provider-only", align: "end", side: "bottom", reactions: "end", text: "plain", local: "ltr", provider: true },
] as const

function Case({ spec }: { spec: typeof cases[number] }) {
  const local = "local" in spec ? spec.local : undefined
  const probe = (
    <section data-case={spec.id} dir={local} style={{ width: 400 }}>
      <BubbleGroup data-group>
        <Bubble align={spec.align} data-bubble style={{ width: 240, height: 72 }}>
          <BubbleContent
            data-content
            style={{ width: 150, height: 38 }}
            render={spec.text === "link" ? <a href="#reply" /> : spec.text === "button" ? <button type="button" /> : undefined}
          >Reply</BubbleContent>
          <BubbleReactions data-reactions align={spec.reactions} side={spec.side}>
            <span data-first style={{ display: "block", width: 10, height: 8 }} />
            <span data-second style={{ display: "block", width: 14, height: 8 }} />
          </BubbleReactions>
        </Bubble>
      </BubbleGroup>
    </section>
  )
  return "provider" in spec ? <DirectionProvider dir="rtl">{probe}</DirectionProvider> : probe
}

createRoot(document.getElementById("root")!).render(
  <main id="authored-direction" dir="ltr" style={{ display: "flex", flexDirection: "column", alignItems: "flex-start", padding: 24, gap: 20 }}>
    {cases.map(spec => <Case key={spec.id} spec={spec} />)}
  </main>
)
