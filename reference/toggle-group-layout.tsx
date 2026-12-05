import { useState } from "react"
import { createRoot } from "react-dom/client"
import { flushSync } from "react-dom"
import { ToggleGroup, ToggleGroupItem } from "./generated/components/toggle-group"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const mode = params.get("mode") === "dark" ? "dark" : "light"
const orientation = params.get("orientation") === "vertical" ? "vertical" : "horizontal"
const spacing = params.get("change") === "size" ? 2 : 0
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(tokens).map(([name, value]) => ["--" + name, value]))

function Scene() {
  const [recipe, setRecipe] = useState({ spacing, size: "default" as "default" | "sm" })
  return <main className={mode === "dark" ? "dark" : ""} style={{
    ...theme, minHeight: "100vh", background: "var(--background)", color: "var(--foreground)",
    padding: 24,
  }}>
    <ToggleGroup data-testid="group" defaultValue={["second"]} orientation={orientation}
      spacing={recipe.spacing} size={recipe.size} variant="outline" aria-label="Display">
      <ToggleGroupItem data-testid="first" value="first">
        <svg data-icon="inline-start" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
          <path d="M4 12h16m-6-6 6 6-6 6" />
        </svg>
      </ToggleGroupItem>
      <ToggleGroupItem data-testid="second" value="second">Toggle</ToggleGroupItem>
    </ToggleGroup>
    <button hidden data-testid="change" onClick={() => flushSync(() => setRecipe(
      params.get("change") === "size"
        ? { ...recipe, size: recipe.size === "default" ? "sm" : "default" }
        : { ...recipe, spacing: recipe.spacing === 0 ? 2 : 0 },
    ))}>Change configuration</button>
  </main>
}

createRoot(document.querySelector("#root")!).render(<Scene />)
