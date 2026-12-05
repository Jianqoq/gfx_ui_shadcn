import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light"
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(variables).map(([key, value]) => [`--${key}`, value]))
const sizes = ["xs", "sm", "default", "lg"] as const
const variants = ["default", "outline", "secondary", "ghost", "destructive", "link"] as const
const text = "Archive 12:45"

function Fixture() {
  return <main className={mode === "dark" ? "dark" : ""} style={{
    ...theme, position: "relative", minHeight: "100vh", color: "var(--foreground)", backgroundColor: "var(--background)",
  }}>
    {["integral", "fractional"].flatMap((origin, rowGroup) =>
      sizes.flatMap((size, row) => variants.map((variant, column) => {
        const id = `${origin}-${size}-${variant}`
        const offset = rowGroup / 2
        return <Button key={id} data-testid={id} style={{
          position: "absolute", left: 24 + column * 142 + offset, top: 24 + (rowGroup * sizes.length + row) * 50 + offset,
        }} size={size} variant={variant}>
          <span data-ink>{text}</span>
        </Button>
      })))}
  </main>
}
createRoot(document.getElementById("root")!).render(<Fixture />)
