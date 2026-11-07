import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Toaster, toast } from "./generated/components/toast"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
const mode = params.get("mode") ?? "light"
document.documentElement.classList.add("style-" + style)
if (mode === "dark") document.documentElement.classList.add("dark")
for (const [key, value] of Object.entries(THEMES.find(theme => theme.name === "neutral")!.cssVars![mode])) {
  document.documentElement.style.setProperty("--" + key, value)
}

function Scene() {
  const [actions, setActions] = React.useState(0)
  const [closed, setClosed] = React.useState(0)
  const [removed, setRemoved] = React.useState(0)
  const [status, setStatus] = React.useState(0)
  React.useEffect(() => {
    const commands = {
      save: () => toast.add({ id: "save", title: "Backtest saved", description: "October replay is in your run library.", type: "success", timeout: 0,
        actionProps: { children: "Undo", onClick: () => setActions(n => n + 1) } }),
      warn: () => toast.add({ id: "warning", title: "Data warning", description: "A price update arrived late.", type: "warning", timeout: 0 }),
      fail: () => toast.add({ id: "error", title: "Order rejected", description: "The session has already closed.", type: "error", timeout: 0,
        onClose: () => setClosed(n => n + 1), onRemove: () => setRemoved(n => n + 1) }),
      update: () => toast.update("warning", { description: "Three price updates arrived late. Verify the historical data before running the backtest again." }),
      clear: () => toast.close(),
      timed: () => toast.add({ id: "timed", title: "Temporary message", description: "Hover to pause.", type: "info", timeout: 1300,
        onRemove: () => setStatus(n => n + 1) }),
    }
    ;(window as any).toastDemo = (name: keyof typeof commands) => { commands[name]() }
  }, [])
  return <Toaster limit={2}>
    <main style={{padding: 24}}>
      <Button variant="outline" data-testid="outside">Outside control</Button>
      <output data-testid="state" hidden>{JSON.stringify({ actions, closed, removed, status })}</output>
    </main>
  </Toaster>
}
createRoot(document.getElementById("root")!).render(<Scene />)
