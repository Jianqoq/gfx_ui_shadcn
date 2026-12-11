import { useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const mode = query.get("mode") === "dark" ? "dark" : "light"
const style = query.get("style") ?? "nova"
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const tokens = Object.fromEntries(Object.entries(variables).map(([name, value]) => ["--" + name, value]))
const items = [{ value: "b", label: "Banana" }, { value: "g", label: "Green Apple" }]

function Icon({ compact = false }: { compact?: boolean }) {
  return <svg aria-hidden="true" data-testid={compact ? "compact" : "icon"}
    className={compact ? "size-2" : undefined} viewBox="0 0 16 16" fill="currentColor">
    <path d="M1 1H15V15H1Z" />
  </svg>
}

function Scene() {
  const [disabled, setDisabled] = useState(false)
  const [stopped, setStopped] = useState(false)
  const [veto, setVeto] = useState(false)
  const [vetoes, setVetoes] = useState(0)
  const [changes, setChanges] = useState(0)
  const [hits, setHits] = useState(0)
  const render = query.has("native") ? { nativeButton: true, render: <button /> } : {}
  return <main className={style + (mode === "dark" ? " dark" : "")}
    style={{ ...tokens, background: "var(--background)", color: "var(--foreground)",
      minHeight: "100vh", padding: "132px 48px 0" }}>
    <Select defaultValue="b" modal={false} items={items} onValueChange={() => setChanges(value => value + 1)}>
      <SelectTrigger data-testid="trigger" aria-label="Fruit" style={{ width: 180 }}>
        <SelectValue data-testid="value" />
      </SelectTrigger>
      <SelectContent alignItemWithTrigger={query.has("aligned")} className={mode === "dark" ? "dark" : ""}
        style={tokens}>
        <SelectItem data-testid="banana" value="b">Banana</SelectItem>
        <SelectItem data-testid="green" value="g" label="Green Apple" aria-label="Green Apple"
          disabled={disabled} {...render} onClick={event => {
            if (veto) {
              setVetoes(value => value + 1)
              event.preventBaseUIHandler()
            }
          }}>
          <Icon />
          <span data-testid="green-label" onClick={event => {
            setHits(value => value + 1)
            if (stopped) event.stopPropagation()
          }}>Green Apple</span>
          <span data-testid="trailing" style={{ display: "flex", alignItems: "center", height: 20 }}>
            <Icon compact />
          </span>
        </SelectItem>
      </SelectContent>
    </Select>
    <button hidden data-testid="stop" onClick={() => flushSync(() => setStopped(value => !value))}>Toggle stop</button>
    <button hidden data-testid="veto" onClick={() => flushSync(() => setVeto(value => !value))}>Toggle veto</button>
    <button hidden data-testid="disable" onClick={() => flushSync(() => setDisabled(value => !value))}>Toggle disabled</button>
    <output hidden data-testid="counts">{changes},{hits}</output>
    <output hidden data-testid="vetoes">{vetoes}</output>
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
