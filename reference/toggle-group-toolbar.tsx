import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import { Toolbar } from "@base-ui/react/toolbar"
import { Button } from "./generated/components/button"
import { ToggleGroup, ToggleGroupItem } from "./generated/components/toggle-group"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const mode = params.get("mode") === "dark" ? "dark" : "light"
const vertical = params.get("scenario") === "vertical"
const rtl = params.get("scenario") === "rtl"
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(tokens).map(([key, value]) => ["--" + key, value]))

function Scene() {
  const [selected, select] = React.useState<string[]>([])
  const [groupDisabled, setGroupDisabled] = React.useState(false)
  const [toolbarDisabled, setToolbarDisabled] = React.useState(false)
  const [count, setCount] = React.useState(0)
  return (
    <DirectionProvider direction={rtl ? "rtl" : "ltr"}>
      <main className={mode === "dark" ? "dark" : ""} style={{
        ...theme, background: "var(--background)", color: "var(--foreground)",
        minHeight: "100vh", padding: 24, display: "flex", gap: 16, alignItems: "start",
      }}>
        <Button variant="outline" data-testid="before">Before</Button>
        <Toolbar.Root aria-label="Formatting" data-testid="toolbar" disabled={toolbarDisabled}
          orientation={vertical ? "vertical" : "horizontal"} loopFocus={!vertical}
          className={vertical ? "flex flex-col gap-2 items-start" : "flex items-center gap-2"}>
          <Toolbar.Button render={<Button variant="outline" />} data-testid="start">Start</Toolbar.Button>
          <Toolbar.Group data-testid="section" disabled={groupDisabled}>
            <ToggleGroup aria-label="Formatting options" data-testid="toggles" orientation="vertical"
              variant="outline" spacing={0} loopFocus={false} onValueChange={select}>
              <ToggleGroupItem value="bold" data-testid="bold">Bold</ToggleGroupItem>
              <ToggleGroupItem value="italic" data-testid="italic" disabled>Italic</ToggleGroupItem>
              <ToggleGroupItem value="underline" data-testid="underline">Underline</ToggleGroupItem>
            </ToggleGroup>
          </Toolbar.Group>
          <Toolbar.Button render={<Button variant="outline" />} disabled data-testid="soft"
            onClick={() => setCount(count + 1)}>Unavailable</Toolbar.Button>
          <Toolbar.Button render={<Button variant="outline" />} data-testid="end"
            onClick={() => setCount(count + 1)}>End</Toolbar.Button>
        </Toolbar.Root>
        <Button variant="outline" data-testid="after">After</Button>
        <button hidden data-testid="group-state" onClick={() => setGroupDisabled(!groupDisabled)} />
        <button hidden data-testid="toolbar-state" onClick={() => setToolbarDisabled(!toolbarDisabled)} />
        <output hidden data-testid="state" data-selected={JSON.stringify(selected)} data-count={count} />
      </main>
    </DirectionProvider>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
