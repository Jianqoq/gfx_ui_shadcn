import { useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Button, buttonVariants } from "./generated/components/button"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const mode = params.get("mode") === "dark" ? "dark" : "light"
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(variables).map(([name, value]) => [`--${name}`, value]))

function Icon({ edge, compact = false }: { edge?: string; compact?: boolean }) {
  return <svg data-testid="icon" data-icon={edge} className={compact ? "size-2" : undefined}
    viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
    <path d="M1 1H15V15H1Z" />
  </svg>
}

function Scene() {
  const [edge, setEdge] = useState<string>()
  const [disabled, setDisabled] = useState(false)
  const [count, setCount] = useState(0)
  const [childClicks, setChildClicks] = useState(0)
  const [stopClick, setStopClick] = useState(false)
  const [linkClicks, setLinkClicks] = useState(0)
  const label = <span data-testid="label">New message</span>
  const clickableLabel = <span data-testid="label" onClick={event => {
    setChildClicks(count => count + 1)
    if (stopClick) event.stopPropagation()
  }}>New message</span>
  const cases = [
    { id: "plain", body: clickableLabel },
    { id: "leading", body: <><Icon edge="inline-start" />{label}</> },
    { id: "trailing", body: <>{label}<Icon edge="inline-end" /></> },
    { id: "nested", body: <><span data-testid="nested-wrap"><Icon edge="inline-start" /></span>{label}</> },
    { id: "explicit", body: <><Icon edge="inline-start" compact />{label}</> },
    { id: "rtl", body: <><Icon edge="inline-start" />{label}</> },
    { id: "square", body: <Icon edge="inline-start" /> },
    { id: "live", body: <><Icon edge={edge} />{label}</> },
    { id: "custom", body: clickableLabel },
  ]
  return <main className={mode === "dark" ? "dark" : ""}
    style={{ ...theme, minHeight: "100vh", background: "var(--background)", color: "var(--foreground)",
      padding: 24,
      display: "flex", flexDirection: "column", gap: 10, alignItems: "start" }}>
    {cases.map(({ id, body }) => <Button key={id} data-testid={id} aria-label={id}
      variant="outline" size={id === "square" ? "icon" : "default"}
      dir={id === "rtl" ? "rtl" : undefined}
      {...(id === "custom" ? {
        nativeButton: false, disabled, render: <span />, onClick: () => setCount(value => value + 1),
      } : {})}>
      {body}
    </Button>)}
    <a data-testid="link" href="#destination" className={buttonVariants({ variant: "outline" })}
      onClick={() => setLinkClicks(count => count + 1)}>
      {label}
    </a>
    <output hidden data-testid="link-clicks">{linkClicks}</output>
    <button hidden data-testid="start" onClick={() => flushSync(() => setEdge("inline-start"))}>Start</button>
    <button hidden data-testid="end" onClick={() => flushSync(() => setEdge("inline-end"))}>End</button>
    <button hidden data-testid="disable" onClick={() => flushSync(() => setDisabled(true))}>Disable</button>
    <button hidden data-testid="stop-click" onClick={() => flushSync(() => setStopClick(value => !value))}>Toggle child click propagation</button>
    <output hidden data-testid="count">{count}</output>
    <output hidden data-testid="child-clicks">{childClicks}</output>
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
