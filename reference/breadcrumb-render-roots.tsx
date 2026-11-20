import * as React from "react"
import { createRoot } from "react-dom/client"
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList } from "./generated/components/breadcrumb"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")

const rootStyle = {
  display: "inline-flex", alignItems: "center", justifyContent: "center",
  width: 24, height: 24, padding: 0, border: 0, background: "transparent",
} as const

function Icon() {
  return <svg aria-hidden="true" width="12" height="12" viewBox="0 0 12 12">
    <rect width="12" height="12" fill="currentColor" />
  </svg>
}

function Scene() {
  const [phase, setPhase] = React.useState("initial")
  const [anchor, setAnchor] = React.useState(0)
  const [button, setButton] = React.useState(0)
  const [replaced, setReplaced] = React.useState(0)
  React.useLayoutEffect(() => {
    const apply = (event: Event) => setPhase((event as CustomEvent<string>).detail)
    window.addEventListener("breadcrumb-render-phase", apply)
    return () => window.removeEventListener("breadcrumb-render-phase", apply)
  }, [])
  const renderTone = phase === "removed" ? undefined : phase === "updated" ? "updated" : "rendered"
  return <main data-phase={phase} data-activations={anchor + "," + button} data-replacement-actions={replaced}
    style={{ padding: 24, color: "#b42318", background: "var(--background)", width: 260, height: 105 }}>
    <style>{'@layer utilities { .rebound-typography { color: #177835; font-size: 18px; } }'}</style>
    <Breadcrumb aria-label="Location">
      <BreadcrumbList style={{ color: "inherit" }}>
        <BreadcrumbItem>
          <BreadcrumbLink data-probe="anchor" href="#destination" style={rootStyle}
            aria-label="Open link"
            onClick={event => { event.preventDefault(); setAnchor(value => value + 1) }}
          ><Icon /></BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <BreadcrumbLink data-probe="button" data-slot="caller" data-tone="caller"
            data-kept="base" style={{ width: 48 }}
            render={<button type="button" data-slot="rendered" data-tone={renderTone}
              style={rootStyle} aria-label="Open button" disabled={phase === "disabled"}
              className={phase === "restored" ? "rebound-typography" : undefined}
              onClick={() => (phase === "restored" ? setReplaced : setButton)(value => value + 1)}>
              <Icon />
            </button>}
          >Caller child</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <BreadcrumbLink data-probe="span" data-tone="caller"
            render={<span data-tone="passive" style={rootStyle}><Icon /></span>}
          />
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
