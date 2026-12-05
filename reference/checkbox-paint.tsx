import React from "react"
import { createRoot } from "react-dom/client"
import { Checkbox } from "./generated/components/checkbox"
import { installDocumentTheme } from "./document-theme"
import cases from "../tests/fixtures/checkbox-paint.json"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")

function Scene() {
  return <main style={{ position: "absolute", inset: 0, background: "var(--background)" }}>
    {cases.map((item, index) => {
      const authored = {
        ...(Object.hasOwn(item, "dataChecked") ? { "data-checked": item.dataChecked } : {}),
        ...(item.dataState ? { "data-state": item.dataState } : {}),
      }
      return <div key={item.id} data-ambient={item.ambient || undefined} style={{
        position: "absolute", height: 20, width: 20,
        top: 18 + Math.floor(index / 5) * 35, left: 18 + (index % 5) * 38,
        color: item.ambient ? "rgb(35, 117, 151)" : undefined,
      }}><Checkbox data-testid={item.id} aria-label={item.id}
        checked={item.checked ?? false} indeterminate={item.mixed ?? false}
        aria-invalid={item.invalid || undefined} style={{ transition: "none" }} {...authored} />
      </div>
    })}
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
