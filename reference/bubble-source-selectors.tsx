import * as React from "react"
import { createRoot } from "react-dom/client"
import { Bubble, BubbleContent } from "./generated/components/bubble"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")

type Variant = "outline" | "ghost"
type Row = {
  id: string
  variant: Variant
  shell?: Record<string, string | undefined>
  child?: string
  render?: React.ReactElement
  raw?: boolean
  wrap?: boolean
}

const data: Row[] = [
  { id: "outline", variant: "outline" },
  { id: "ghost", variant: "ghost" },
  { id: "ghost-data-only", variant: "outline", shell: { "data-variant": "ghost" } },
  { id: "ghost-prop-only", variant: "ghost", shell: { "data-variant": "outline" } },
  { id: "ghost-data-removed", variant: "ghost", shell: { "data-variant": undefined } },
  { id: "caller-align", variant: "outline", shell: { "data-align": "end" } },
  { id: "caller-content-slot", variant: "outline", child: "caller" },
  { id: "render-content-slot", variant: "outline", render: <button type="button" data-slot="rendered" /> },
  { id: "both-content-slots", variant: "outline", child: "caller", render: <button type="button" data-slot="rendered" /> },
  { id: "render-slot-removed", variant: "outline", child: "caller", render: <button type="button" data-slot={undefined} /> },
  { id: "render-default-slot", variant: "outline", render: <button type="button" /> },
  { id: "raw-direct-child", variant: "outline", raw: true },
  { id: "raw-wrapped-child", variant: "outline", raw: true, wrap: true },
]

function Probe({ row }: { row: Row }) {
  const boxStyle = { width: row.id === "caller-align" ? 140 : 500, height: 36 }
  const child = row.raw ? (
    <div style={boxStyle} data-part data-slot="bubble-content">Custom content</div>
  ) : (
    <BubbleContent
      style={boxStyle}
      data-part
      data-note="caller-note"
      {...(row.child === undefined ? {} : { "data-slot": row.child })}
      render={row.render}
    >Custom content</BubbleContent>
  )
  return (
    <section style={{ width: 320, display: "flex", flexDirection: "column" }} data-probe={row.id}>
      <Bubble variant={row.variant} data-shell {...row.shell}>
        {row.wrap ? <div>{child}</div> : child}
      </Bubble>
    </section>
  )
}

createRoot(document.getElementById("root")!).render(
  <main style={{ padding: 20, display: "grid", gridTemplateColumns: "repeat(2, 320px)", gap: 20 }}>
    {data.map(row => <Probe key={row.id} row={row} />)}
  </main>
)
