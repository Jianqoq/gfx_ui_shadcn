import { DirectionProvider } from "@base-ui/react/direction-provider"
import { useLayoutEffect, useState } from "react"
import { createRoot } from "react-dom/client"
import { THEMES } from "../upstream/themes"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
const flow = (name: string) => params.get(name) === "rtl" ? "rtl" : "ltr"
const side = params.get("logical") === "true" ? "inline-start" : "bottom"
const neutral = THEMES.find(theme => theme.name === "neutral")!.cssVars!
const aligned = params.get("aligned") === "true"
const long = params.get("long") === "true"
const items = long
  ? Array.from({ length: 30 }, (_, i) => ({ value: String(i), label: `Option ${i}` }))
  : [{ value: "apple", label: "Apple" }, { value: "banana", label: "Banana" }]

document.documentElement.dir = flow("popup")
document.body.className = `style-${style}`
document.body.style.background = "var(--background)"
for (const [key, value] of Object.entries(neutral.light)) {
  document.body.style.setProperty("--" + key, String(value))
}
function Scene() {
  const [direction, setDirection] = useState(flow("behavior"))
  useLayoutEffect(() => {
    if (!aligned) return
    const change = (event: Event) => setDirection((event as CustomEvent<"ltr" | "rtl">).detail)
    document.addEventListener("select-direction-change", change)
    return () => document.removeEventListener("select-direction-change", change)
  }, [])
  return <DirectionProvider direction={direction}>
    <main>
      <Select defaultValue={long ? "15" : "apple"} modal={false} items={items}>
        <div data-direction={direction} dir={flow("trigger")} style={{ position: "absolute", left: side === "bottom" ? 260 : 220, top: Number(params.get("top") ?? 60) }}>
          <SelectTrigger data-testid="direction-trigger" style={{ width: 120 }}>
            <SelectValue data-testid="direction-value" />
          </SelectTrigger>
        </div>
        <SelectContent data-testid="direction-popup" alignItemWithTrigger={aligned} align="end" side={side}>
          {items.map(({ value, label }) => (
            <SelectItem key={value} data-testid={"direction-" + value} value={value}>{label}</SelectItem>
          ))}
        </SelectContent>
      </Select>
    </main>
  </DirectionProvider>
}

createRoot(document.getElementById("root")!).render(<Scene />)
