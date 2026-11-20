import * as React from "react"
import { createRoot } from "react-dom/client"
import { Bubble, BubbleContent } from "./generated/components/bubble"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")

const cases = [
  "static-inner",
  "positioned-content",
  "positioned-middle",
  "clipped-containing-block",
  "nested-static-clips",
  "positioned-subtree",
] as const

function Fixture() {
  return (
    <main style={{ backgroundColor: "#e8ebef", padding: 12, display: "grid", gridTemplateColumns: "repeat(3, 276px)", gap: 12 }}>
      {cases.map(id => {
        const nested = id === "positioned-middle" || id === "nested-static-clips"
        const positionedMiddle = id === "positioned-middle"
        const clipContainingBlock = id === "clipped-containing-block"
        const target = (
          <span data-positioned style={{
            position: "absolute", display: "block", backgroundColor: "#d9377d",
            left: clipContainingBlock ? 172 : 103, top: 25, width: 18, height: 12,
          }}>
            {id === "positioned-subtree" && <span data-positioned-leaf style={{ display: "block", width: 18, height: 12, background: "#d9377d" }} />}
          </span>
        )
        return (
          <section key={id} data-case={id} style={{ display: "flex", flexDirection: "column", background: "#e8ebef", height: 121 }}>
            <Bubble data-shell variant="ghost" style={{
              width: 168, height: 96, marginLeft: 12, marginTop: 6,
              overflow: clipContainingBlock ? "hidden" : "visible",
            }}>
              <BubbleContent data-inner style={{
                position: id === "positioned-content" ? "relative" : "static",
                width: 80, height: 44, marginLeft: 15, marginTop: 12, background: "#ffffff",
              }}>
                <span data-normal style={{ display: "block", width: 141, height: 8, background: "#249562" }} />
                {nested ? (
                  <span data-middle style={{
                    position: positionedMiddle ? "relative" : "static", overflow: "hidden",
                    display: "block", width: 54, height: 26, padding: 0,
                  }}>{target}</span>
                ) : target}
              </BubbleContent>
            </Bubble>
          </section>
        )
      })}
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Fixture />)
