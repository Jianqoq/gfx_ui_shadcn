import * as React from "react"
import { createRoot } from "react-dom/client"
import {
  Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
} from "./generated/components/breadcrumb"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")

const samples = [
  ["identifier", "ReleaseCandidateIdentifier20261120"],
  ["words", "Latest ReleaseCandidateIdentifier20261120 notes"],
  ["graphemes", "Zürich A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308A\u0308"],
] as const

function Scene() {
  return <main style={{ display: "flex", flexDirection: "column", gap: 8, padding: 16 }}>
    {samples.flatMap(([name, label]) => [false, true].map(current => {
      const id = name + (current ? "-page" : "-link")
      const props = { "data-wrap-label": id, style: { minWidth: 0 } }
      return <Breadcrumb key={id} style={{ width: 480 }}>
        <BreadcrumbList>
          <BreadcrumbItem style={{ minWidth: 0 }}>
            {current
              ? <BreadcrumbPage {...props}>{label}</BreadcrumbPage>
              : <BreadcrumbLink href="#document" {...props}>{label}</BreadcrumbLink>}
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
    }))}
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
