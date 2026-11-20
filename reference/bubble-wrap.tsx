import * as React from "react"
import { createRoot } from "react-dom/client"
import { Bubble, BubbleContent } from "./generated/components/bubble"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")

const samples = [
  ["word", "Before SupercalifragilisticexpialidociousVeryLongToken after"],
  ["sentences", "Short words fit on a line before wrapping naturally"],
  ["identifier", "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6"],
  ["grapheme", "Zürich Zeiten A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308"],
] as const

function Scene() {
  return (
    <main style={{ width: 920, padding: 24, display: "grid", gridTemplateColumns: "repeat(3, 1fr)", gap: 24 }}>
      {samples.flatMap(([sample, text]) => ["text", "button", "link"].map(part => (
        <section key={sample + "-" + part} data-probe-host style={{ width: 230 }}>
          <Bubble variant="secondary" data-probe-bubble>
            <BubbleContent
              data-testid={sample + "-" + part}
              render={part === "button" ? <button type="button" /> : part === "link" ? <a href="#sample" /> : undefined}
            >{text}</BubbleContent>
          </Bubble>
        </section>
      )))}
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
