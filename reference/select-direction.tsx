import { DirectionProvider } from "@base-ui/react/direction-provider"
import { createRoot } from "react-dom/client"
import { THEMES } from "../upstream/themes"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
const flow = (name: string) => params.get(name) === "rtl" ? "rtl" : "ltr"
const side = params.get("logical") === "true" ? "inline-start" : "bottom"
const neutral = THEMES.find(theme => theme.name === "neutral")!.cssVars!
const items = [{ value: "apple", label: "Apple" }, { value: "banana", label: "Banana" }]

document.documentElement.dir = flow("popup")
document.body.className = `style-${style}`
document.body.style.background = "var(--background)"
for (const [key, value] of Object.entries(neutral.light)) {
  document.body.style.setProperty("--" + key, String(value))
}
createRoot(document.getElementById("root")!).render(
  <DirectionProvider direction={flow("behavior")}>
    <main>
      <Select defaultValue="apple" modal={false} items={items}>
        <div dir={flow("trigger")} style={{ position: "absolute", left: side === "bottom" ? 260 : 220, top: 60 }}>
          <SelectTrigger data-testid="direction-trigger" style={{ width: 120 }}>
            <SelectValue data-testid="direction-value" />
          </SelectTrigger>
        </div>
        <SelectContent data-testid="direction-popup" alignItemWithTrigger={false} align="end" side={side}>
          {items.map(({ value, label }) => (
            <SelectItem key={value} data-testid={"direction-" + value} value={value}>{label}</SelectItem>
          ))}
        </SelectContent>
      </Select>
    </main>
  </DirectionProvider>
)
