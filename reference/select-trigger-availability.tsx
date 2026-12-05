import { useState } from "react"
import { createRoot } from "react-dom/client"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
const mode = params.get("mode") === "dark" ? "dark" : "light"
const vars = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const tokens = Object.fromEntries(Object.entries(vars).map(([name, value]) => [`--${name}`, value]))

function Scene() {
  const [disabled, setDisabled] = useState(!params.has("space") || params.has("disabled"))
  const [readOnly, setReadOnly] = useState(false)
  const native = params.has("native")
  return (
    <main className={`style-${style}${mode === "dark" ? " dark" : ""}`}
      style={{ ...tokens, display: "flex", alignItems: "center", gap: 16, padding: 24 }}>
      <button type="button" data-testid="before">Before</button>
      <Select defaultValue="b" items={[{ value: "b", label: "Banana" }, { value: "g", label: "Green Apple" }]}
        modal={false} readOnly={readOnly}>
        <SelectTrigger aria-label="Fruit" {...(native ? {} : { nativeButton: false, render: <span /> })}
          data-testid="subject" disabled={disabled} style={{ width: 140, transitionDuration: "0ms" }}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent alignItemWithTrigger={false}>
          <SelectItem value="b">Banana</SelectItem>
          <SelectItem value="g">Green Apple</SelectItem>
        </SelectContent>
      </Select>
      <button type="button" data-testid="after">After</button>
      <button type="button" data-testid="enable" tabIndex={-1} onClick={() => setDisabled(false)}>Enable</button>
      <button type="button" data-testid="disable" tabIndex={-1} onClick={() => setDisabled(true)}>Disable</button>
      <button type="button" data-testid="readonly" tabIndex={-1} onClick={() => setReadOnly(true)}>Read only</button>
    </main>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
