import { useEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const native = query.get("root") !== "custom"
const Tag = native ? "button" : "div"
const items = [{ value: "a", label: "Alpha" }, { value: "b", label: "Bravo" }]
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars.light
const tokens = Object.fromEntries(Object.entries(variables).map(([key, value]) => ["--" + key, value]))

function Scene() {
  const [value, setValue] = useState("a")
  const [compact, setCompact] = useState(false)
  const [disabled, setDisabled] = useState(false)
  const [readOnly, setReadOnly] = useState(false)
  const [keys, setKeys] = useState<string[]>([])
  const [clicks, setClicks] = useState(0)
  const [presses, setPresses] = useState(0)
  const [pointerPresses, setPointerPresses] = useState(0)
  const [changes, setChanges] = useState<{ open: boolean, reason: string }[]>([])
  useEffect(() => {
    const dispatch = (event: Event) => {
      switch ((event as CustomEvent<string>).detail) {
        case "reconfigure": setCompact(true); break
        case "publish-b": setValue("b"); break
        case "disable": setDisabled(true); break
        case "enable": setDisabled(false); break
        case "read-only": setReadOnly(true); break
        case "editable": setReadOnly(false); break
      }
    }
    window.addEventListener("select-trigger-command", dispatch)
    return () => window.removeEventListener("select-trigger-command", dispatch)
  }, [])
  return <form data-testid="form" className={style}
    style={{ ...tokens, padding: "100px 48px 0", minHeight: "100vh", background: "var(--background)", color: "var(--foreground)" }}>
    <Select name="choice" required modal={false} items={items} value={value} readOnly={readOnly}
      onValueChange={setValue} onOpenChange={(open, details) => {
        setChanges(events => [...events, { open, reason: details.reason }])
      }}>
      <SelectTrigger
        aria-label="Choose desk" nativeButton={native} disabled={disabled}
        onClick={() => setClicks(count => count + 1)}
        onKeyDown={event => {
          if (event.key === "Enter" || event.key === " ") setKeys(keys => [...keys, event.key])
          if (event.key === "Enter" && event.shiftKey) {
            event.preventDefault()
            event.preventBaseUIHandler()
          }
        }}
        render={(props, state) => <Tag {...props}
          onPointerDown={event => {
            setPointerPresses(count => count + 1)
            props.onPointerDown?.(event)
          }}
          onMouseDown={event => {
            setPresses(count => count + 1)
            props.onMouseDown?.(event)
          }}
          onClick={event => {
            if (!native && disabled) setClicks(count => count + 1)
            props.onClick?.(event)
          }}
          data-testid="trigger" data-author="caller"
          data-projection={[state.value, state.open, state.disabled, state.readOnly, state.placeholder, state.popupSide ?? ""].join("/")}
          style={{ ...props.style, width: compact ? 208 : 228 }}
        />}>
        <span data-testid="charm" aria-hidden style={{ display: "block", width: 12, height: 12, flexShrink: 0, background: "currentColor" }} />
        <SelectValue />
      </SelectTrigger>
      <SelectContent data-testid="popup" alignItemWithTrigger={query.has("aligned")} style={tokens}>
        {items.map(item => <SelectItem key={item.value} data-testid={item.value} value={item.value}>{item.label}</SelectItem>)}
      </SelectContent>
    </Select>
    <output hidden data-testid="metadata">{JSON.stringify({ value, keys, clicks, presses, pointerPresses, changes })}</output>
  </form>
}
createRoot(document.getElementById("root")!).render(<Scene />)
