import { createRoot } from "react-dom/client"
import { THEMES } from "../upstream/themes"
import { Selects } from "./selects"
import "./generated/reference.css"

const style = new URLSearchParams(location.search).get("style") ?? "nova"
const neutral = THEMES.find(theme => theme.name === "neutral")!.cssVars!
const theme = (mode: "light" | "dark") =>
  Object.fromEntries(Object.entries(neutral[mode]).map(([key, value]) => [`--${key}`, value]))

createRoot(document.getElementById("root")!).render(<Selects style={style} theme={theme} />)
