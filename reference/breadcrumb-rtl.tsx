import * as React from "react"
import { createRoot } from "react-dom/client"
import {
  Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
} from "./generated/components/breadcrumb-rtl"
import { DirectionProvider } from "./generated/components/direction"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const width = Number(params.get("trailWidth") ?? 168)

const probe = (name: string) => ({ "data-probe": name })
const box = (width: number, background: string) => ({
  display: "inline-block", width, height: 20, background, borderRadius: 2,
})

function Trail({ name, dir }: { name: string; dir?: "ltr" }) {
  return (
    <Breadcrumb dir={dir} style={{ width }} data-trail={name}>
      <BreadcrumbList {...probe("list")}>
        <BreadcrumbItem {...probe("item")}>
          <BreadcrumbLink href="#first" aria-label={name + " first"} {...probe("first")} style={box(25, "#b42318")} />
          <BreadcrumbLink href="#second" aria-label={name + " second"} {...probe("second")} style={box(27, "#175cd3")} />
        </BreadcrumbItem>
        <BreadcrumbSeparator {...probe("default")} />
        <BreadcrumbSeparator {...probe("custom")}>
          <svg viewBox="0 0 14 14" aria-hidden="true">
            <rect x="2" y="3" width="3" height="8" fill="#157b53" />
          </svg>
        </BreadcrumbSeparator>
        <BreadcrumbItem {...probe("last")}>
          <BreadcrumbPage aria-label={name + " current"} {...probe("page")} style={box(44, "#65758b")} />
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  )
}

type Phase = "initial" | "css-rtl" | "context-rtl" | "both-rtl" | "reset"

function Scene() {
  const [phase, setPhase] = React.useState<Phase>("initial")
  React.useLayoutEffect(() => {
    const apply = (event: Event) => setPhase((event as CustomEvent<Phase>).detail)
    window.addEventListener("breadcrumb-direction-phase", apply)
    return () => window.removeEventListener("breadcrumb-direction-phase", apply)
  }, [])
  const nativeDirection = phase === "css-rtl" || phase === "both-rtl" ? "rtl" : "ltr"
  const primitiveDirection = phase === "context-rtl" || phase === "both-rtl" ? "rtl" : "ltr"
  return <DirectionProvider direction={primitiveDirection}>
    <main dir={nativeDirection} data-phase={phase}
      style={{
        display: "flex", flexDirection: "column", alignItems: "start",
        gap: 16, padding: 20, background: "var(--background)", color: "var(--foreground)",
      }}>
      <Trail name="inherited" />
      <Trail name="nested-ltr" dir="ltr" />
    </main>
  </DirectionProvider>
}
createRoot(document.getElementById("root")!).render(<Scene />)
