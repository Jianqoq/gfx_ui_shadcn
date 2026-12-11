import { useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const mode = query.has("dark") ? "dark" : "light"
const style = query.get("style") ?? "nova"
const native = query.has("native")
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const tokens = Object.fromEntries(Object.entries(variables).map(([name, value]) => ["--" + name, value]))
const items = [{ value: "b", label: "Banana" }, { value: "g", label: "Green Apple" }]

function Scene() {
  const [disabled, setDisabled] = useState(false)
  const [keyVeto, setKeyVeto] = useState(true)
  const [clickVeto, setClickVeto] = useState(true)
  const [keys, setKeys] = useState(0)
  const [clicks, setClicks] = useState(0)
  const render = native
    ? <button data-authored="button" style={{ paddingInlineStart: 12 }} />
    : ((props, state) => <section {...props} data-authored="section"
        style={{ ...props.style, paddingInlineStart: state.highlighted ? 18 : 12 }} />)
  return <main className={style + (mode === "dark" ? " dark" : "")}
    style={{ ...tokens, background: "var(--background)", color: "var(--foreground)",
      minHeight: "100vh", padding: "132px 48px 0" }}>
    <Select defaultValue="b" items={items} modal={false}>
      <SelectTrigger data-testid="trigger" aria-label="Fruit" style={{ width: 180 }}>
        <SelectValue data-testid="value" />
      </SelectTrigger>
      <SelectContent alignItemWithTrigger={query.has("aligned")} className={mode === "dark" ? "dark" : ""} style={tokens}>
        <SelectItem value="b">Banana</SelectItem>
        <SelectItem value="g" label="Green Apple" data-testid="option" nativeButton={native}
          render={render} disabled={disabled} onKeyDown={event => {
            if (keyVeto && event.key === " ") {
              setKeys(value => value + 1)
              event.preventBaseUIHandler()
              event.preventDefault()
            }
          }} onClick={event => {
            setClicks(value => value + 1)
            if (clickVeto) event.preventBaseUIHandler()
          }}>
          <span data-testid="label">Green Apple</span>
        </SelectItem>
      </SelectContent>
    </Select>
    <button hidden data-testid="key-veto" onClick={() => flushSync(() => setKeyVeto(value => !value))}>Toggle key veto</button>
    <button hidden data-testid="click-veto" onClick={() => flushSync(() => setClickVeto(value => !value))}>Toggle click veto</button>
    <button hidden data-testid="disable" onClick={() => flushSync(() => setDisabled(value => !value))}>Toggle disabled</button>
    <output hidden data-testid="counts">{keys},{clicks}</output>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
