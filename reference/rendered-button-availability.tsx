import { useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Toggle } from "./generated/components/toggle"
import { ToggleGroup, ToggleGroupItem } from "./generated/components/toggle-group"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const profile = params.get("profile") ?? "button-native"
const mode = params.get("mode") === "dark" ? "dark" : "light"
const nativeButton = !profile.endsWith("-custom")
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(tokens).map(([name, value]) => ["--" + name, value]))

function Scene() {
  const [disabled, setDisabled] = useState(true)
  const [outerDisabled, setOuterDisabled] = useState(false)
  const [count, setCount] = useState(0)
  const activate = () => setCount(value => value + 1)
  const props = {
    nativeButton, disabled, render: nativeButton ? undefined : <span />,
    "data-testid": "subject", variant: "outline" as const, style: { transitionDuration: "0ms" },
  }
  return <main className={mode === "dark" ? "dark" : ""} style={{
    ...theme, minHeight: "100vh", background: "var(--background)", color: "var(--foreground)",
    padding: 24, display: "flex", gap: 16, alignItems: "start",
  }}>
    <Button data-testid="before" variant="outline">Before</Button>
    <fieldset disabled={outerDisabled} style={{ margin: 0, padding: 0, border: 0 }}>
      {profile.startsWith("group-")
        ? <ToggleGroup aria-label="Options" variant="outline" spacing={0}>
            <ToggleGroupItem {...props} value="subject" onPressedChange={activate}>Subject</ToggleGroupItem>
            <ToggleGroupItem data-testid="peer" value="peer">Peer</ToggleGroupItem>
          </ToggleGroup>
        : profile.startsWith("toggle-")
          ? <Toggle {...props} onPressedChange={activate}>Subject</Toggle>
          : <Button {...props} focusableWhenDisabled={profile === "button-focusable"}
              onClick={activate}>Subject</Button>}
    </fieldset>
    <Button data-testid="after" variant="outline">After</Button>
    <output hidden data-testid="count">{count}</output>
    <button hidden data-testid="enable" onClick={() => flushSync(() => setDisabled(false))}>Enable</button>
    <button hidden data-testid="disable" onClick={() => flushSync(() => setDisabled(true))}>Disable</button>
    <button hidden data-testid="gate" onClick={() => flushSync(() => setOuterDisabled(true))}>Disable fieldset</button>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
