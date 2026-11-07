import * as React from "react"
import { createRoot } from "react-dom/client"
import {
  Trace, TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleTrigger,
  TraceDescription, TraceIcon, TraceLine, TraceTitle,
} from "./generated/components/trace"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
const mode = params.get("mode") ?? "light"
const scene = params.get("scene") ?? "wide"
const width = scene === "narrow" ? 148 : 420
const rtl = scene === "rtl"
const animated = scene === "motion"
const theme = Object.fromEntries(Object.entries(
  THEMES.find(value => value.name === "neutral")!.cssVars![mode],
).map(([key, value]) => ["--" + key, value]))
const detail = "Details retain their own content and wrap long words such as reproducibleWorkspaceOutputWithoutSpaces."

function Glyph() {
  return <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-label="Decorative activity icon" role="img">
    <path d="M5 7h14M5 12h14M5 17h9"/>
  </svg>
}

type Status = "running" | "error" | "pending"
type Commands = { allow: boolean; open?: boolean; status?: Status | "idle" }
function Line({ id, title, description, status, trailing }: { id: string; title: string; description?: string; status?: Status; trailing?: boolean }) {
  return <TraceLine data-testid={id} status={status}>
    <TraceIcon data-testid={id + "-icon"}><Glyph/></TraceIcon>
    <TraceTitle data-testid={id + "-title"}>{title}</TraceTitle>
    {trailing && <TraceIcon data-testid={id + "-trailing"}><Glyph/></TraceIcon>}
    {description && <TraceDescription data-testid={id + "-desc"}>{description}</TraceDescription>}
  </TraceLine>
}

function Scene() {
  const [status, setStatus] = React.useState<Status | "idle">("running")
  const [open, setOpen] = React.useState(true)
  const [actions, setActions] = React.useState(0)
  const [links, setLinks] = React.useState(0)
  const [attempts, setAttempts] = React.useState(0)
  const allow = React.useRef(false)
  React.useLayoutEffect(() => {
    Object.assign(window, { traceCommand: (command: Partial<Commands>) => {
      if (command.allow !== undefined) allow.current = command.allow
      if (command.open !== undefined) setOpen(command.open)
      if (command.status !== undefined) setStatus(command.status)
    }})
  }, [])
  return <main className={"style-" + style + (mode === "dark" ? " dark" : "")}
      dir={rtl ? "rtl" : "ltr"} data-animated={animated}
      style={{ ...theme, boxSizing: "border-box", display: "flex", flexDirection: "column",
        alignItems: "flex-start", width: "100%", minHeight: "100vh", padding: 24,
        background: "var(--background)", color: "var(--foreground)" } as React.CSSProperties}>
    {!animated && <style>{'main[data-animated="false"] * { transition-duration: 0s !important; }'}</style>}
    <div style={{ width }}>
      <Trace data-testid="trace">
        <Line id="idle" title="Read project files" description="1.7s" trailing/>
        <Line id="status" title="Analyzing the execution trace" description="0.4s" status={status === "idle" ? undefined : status}/>
        <Line id="pending" title="Waiting for the workspace" description="2.1s" status="pending"/>
        <button type="button" data-testid="action" onClick={() => setActions(n => n + 1)}>
          <Line id="action-line" title="Show full output"/>
        </button>
        <a href="#details" data-testid="link" onClick={e => { e.preventDefault(); setLinks(n => n + 1) }}>
          <Line id="link-line" title="Open source"/>
        </a>
        <TraceCollapsible data-testid="collapsible">
          <TraceCollapsibleTrigger data-testid="trigger">
            <Line id="trigger-line" title="Ran build checks" description="5.0s"/>
          </TraceCollapsibleTrigger>
          <TraceCollapsibleContent data-testid="content">
            <span data-testid="detail">{detail}</span>
          </TraceCollapsibleContent>
        </TraceCollapsible>
        <TraceCollapsible data-testid="controlled" open={open} onOpenChange={(next, details) => {
          setAttempts(n => n + 1)
          if (allow.current) setOpen(next)
          else details.cancel()
        }}>
          <TraceCollapsibleTrigger data-testid="controlled-trigger">
            <Line id="controlled-line" title="Build failed" status="error"/>
          </TraceCollapsibleTrigger>
          <TraceCollapsibleContent keepMounted data-testid="controlled-content">
            <span data-testid="controlled-detail">Review the task output.</span>
          </TraceCollapsibleContent>
        </TraceCollapsible>
      </Trace>
    </div>
    <output hidden data-testid="values">{JSON.stringify({ actions, links, attempts, open })}</output>
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene/>)
