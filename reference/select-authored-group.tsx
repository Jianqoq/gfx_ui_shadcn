import { useEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import { Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue } from "./generated/components/select"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const mode = query.get("mode") ?? "light"
const theme = THEMES.find(theme => theme.name === "neutral")!.cssVars
const tokens = Object.fromEntries(Object.entries(theme[mode === "dark" ? "dark" : "light"]).map(([key, value]) => ["--" + key, value]))
if (mode === "dark") document.documentElement.classList.add("dark")

function Scene() {
  const [primary, setPrimary] = useState(true)
  const [secondary, setSecondary] = useState(false)
  const [caption, setCaption] = useState("US")
  const [generation, setGeneration] = useState(0)
  useEffect(() => {
    function dispatch(event: Event) {
      switch ((event as CustomEvent<string>).detail) {
        case "rename": setCaption("European"); break
        case "add-secondary": setSecondary(true); break
        case "rename-inactive": setCaption("Pacific"); break
        case "remove-primary": setPrimary(false); break
        case "attach-primary": setPrimary(true); break
        case "replace":
          setCaption("Global")
          setGeneration(generation => generation + 1)
          break
      }
    }
    window.addEventListener("select-group-command", dispatch)
    return () => window.removeEventListener("select-group-command", dispatch)
  }, [])
  return <div className={style} style={{ ...tokens, padding: "60px 40px", minHeight: "100vh", background: "var(--background)", color: "var(--foreground)" }}>
    <Select defaultOpen modal={false} defaultValue="a">
      <SelectTrigger style={{ width: 320 }}><SelectValue /></SelectTrigger>
      <SelectContent alignItemWithTrigger={false} style={tokens}>
        <SelectGroup render={<section data-testid="outer" data-author="outer" />}>
          {primary && <SelectLabel key={generation} id="select-primary"
            render={<div data-testid="primary" data-author="primary" style={{ display: "flex", alignItems: "center", gap: 6 }} />}>
            <span aria-hidden data-testid="mark" style={{ width: 12, height: 12, flexShrink: 0, background: "currentColor" }} />
            <span>{caption}</span><span>markets</span>
          </SelectLabel>}
          {secondary && <SelectLabel id="select-secondary" data-testid="secondary">Watchlist</SelectLabel>}
          <SelectItem value="a">AAPL</SelectItem>
          <SelectGroup render={<article data-testid="inner" data-author="inner" />}>
            <SelectLabel id="select-inner" data-testid="inner-label">Crypto</SelectLabel>
            <SelectItem value="b">BTC</SelectItem>
          </SelectGroup>
        </SelectGroup>
      </SelectContent>
    </Select>
  </div>
}
createRoot(document.getElementById("root")!).render(<Scene />)
