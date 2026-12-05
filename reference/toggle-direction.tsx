import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import { Button } from "./generated/components/button"
import { Toggle } from "./generated/components/toggle"
import { ToggleGroup, ToggleGroupItem } from "./generated/components/toggle-group"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light"
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(tokens).map(([key, value]) => ["--" + key, value]))
const opposite = (direction: "ltr" | "rtl") => direction === "ltr" ? "rtl" : "ltr"

function Arrow({ marker }: { marker: "inline-start" | "inline-end" }) {
  return <svg data-part="icon" data-icon={marker} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><path d="M4 12h16m-6-6 6 6-6 6"/></svg>
}

function Scene() {
  const [layout, setLayout] = React.useState<"ltr" | "rtl">("ltr")
  const [keys, setKeys] = React.useState<"ltr" | "rtl">("ltr")
  return (
    <DirectionProvider direction={keys}>
      <main className={mode === "dark" ? "dark" : ""} dir={layout} style={{
        ...theme, background: "var(--background)", color: "var(--foreground)", minHeight: "100vh",
        padding: 24, display: "flex", flexDirection: "column", gap: 12, alignItems: "start",
      }}>
        <Toggle data-testid="start" variant="outline" size="sm">
          <Arrow marker="inline-start"/><span data-part="label">Start</span>
        </Toggle>
        <Toggle data-testid="end" variant="outline" size="lg">
          <span data-part="label">End</span><Arrow marker="inline-end"/>
        </Toggle>
        <Toggle data-testid="local" dir="ltr" variant="outline">
          <Arrow marker="inline-start"/><span data-part="label">Local LTR</span>
        </Toggle>
        <ToggleGroup aria-label="Joined" variant="outline" spacing={0}>
          <ToggleGroupItem value="a" data-testid="joined-a">
            <Arrow marker="inline-start"/><span data-part="label">A</span>
          </ToggleGroupItem>
          <ToggleGroupItem value="b" data-testid="joined-b"><span data-part="label">B</span></ToggleGroupItem>
          <ToggleGroupItem value="c" data-testid="joined-c">
            <span data-part="label">C</span><Arrow marker="inline-end"/>
          </ToggleGroupItem>
        </ToggleGroup>
        <ToggleGroup aria-label="Vertical" variant="outline" spacing={0} orientation="vertical">
          <ToggleGroupItem value="x" data-testid="vertical-x">
            <Arrow marker="inline-start"/><span data-part="label">Short</span>
          </ToggleGroupItem>
          <ToggleGroupItem value="y" data-testid="vertical-y">
            <span data-part="label">Longer label</span><Arrow marker="inline-end"/>
          </ToggleGroupItem>
        </ToggleGroup>
        <div className="flex gap-2">
          <Button data-testid="layout" variant="outline" onClick={() => setLayout(opposite(layout))}>Layout</Button>
          <Button data-testid="keys" variant="outline" onClick={() => setKeys(opposite(keys))}>Keys</Button>
        </div>
      </main>
    </DirectionProvider>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
