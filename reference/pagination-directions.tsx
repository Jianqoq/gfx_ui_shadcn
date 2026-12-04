import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "./generated/components/direction"
import * as ordinary from "./generated/components/pagination"
import * as nova from "./generated/nova/pagination-logical"
import * as vega from "./generated/vega/pagination-logical"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const palette = query.get("palette") ?? "light"
const recipe = query.get("recipe") === "logical" ? (style === "vega" ? vega : nova) : ordinary
const { Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink, PaginationNext, PaginationPrevious } = recipe
installDocumentTheme(style, palette)
type Phase = "initial" | "context" | "inherited" | "reset" | "restored"

function Scene() {
  const [phase, setPhase] = React.useState<Phase>("initial")
  React.useEffect(() => {
    Object.assign(window, { setPaginationDirectionPhase: setPhase })
  }, [])
  return <DirectionProvider direction={phase === "context" ? "rtl" : "ltr"}>
    <main dir={phase === "inherited" || phase === "reset" ? "rtl" : "ltr"}
      data-phase={phase} style={{ padding: 24 }}>
      <Pagination data-testid="pagination" dir={phase === "reset" ? "ltr" : undefined}>
        <PaginationContent>
          <PaginationItem><PaginationPrevious data-testid="previous" href="#previous"/></PaginationItem>
          <PaginationItem><PaginationLink data-testid="current" href="#current" isActive>2</PaginationLink></PaginationItem>
          <PaginationItem><PaginationEllipsis data-testid="ellipsis"/></PaginationItem>
          <PaginationItem><PaginationNext data-testid="next" href="#next"/></PaginationItem>
        </PaginationContent>
      </Pagination>
    </main>
  </DirectionProvider>
}
createRoot(document.getElementById("root")!).render(<Scene />)
