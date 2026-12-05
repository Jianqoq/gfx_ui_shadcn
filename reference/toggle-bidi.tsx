import { createRoot } from "react-dom/client"
import { Toggle } from "./generated/components/toggle"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light"
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(tokens).map(([name, value]) => ["--" + name, value]))
const examples = [
  ["arabic", "Buy بيع 12.5"],
  ["hebrew", "Buy קנה 12.5"],
  ["han", "买入 BTC 12.5"],
  ["symbols", "Buy ⚙️ بيع 12.5"],
]

createRoot(document.querySelector("#root")!).render(
  <main className={mode === "dark" ? "dark" : ""} style={{
    ...theme, padding: 24, minHeight: "100vh", color: "var(--foreground)",
    background: "var(--background)", display: "flex", gap: 24,
  }}>
    {["ltr", "rtl"].map(direction => (
      <section dir={direction} key={direction} className="flex flex-col items-start gap-2">
        {examples.map(([id, label]) => (
          <Toggle variant="outline" size="sm" key={id}>
            <svg viewBox="0 0 24 24" data-icon="inline-start" aria-hidden="true"
              fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M4 12h16m-6-6 6 6-6 6" />
            </svg>
            <span data-bidi-case={direction + "-" + id}>{label}</span>
          </Toggle>
        ))}
      </section>
    ))}
  </main>,
)
