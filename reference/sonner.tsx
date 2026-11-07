import * as React from "react"
import { createRoot } from "react-dom/client"
import { ThemeProvider } from "next-themes"
import { toast } from "sonner"
import { Button } from "./generated/components/button"
import { Toaster } from "./generated/components/sonner"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
const mode = params.get("mode") ?? "light"
const placement = params.has("placement")
document.documentElement.classList.add("style-" + style)
for (const [key, value] of Object.entries(THEMES.find(theme => theme.name === "neutral")!.cssVars![mode])) {
  document.documentElement.style.setProperty("--" + key, value)
}

function Scene() {
  const [counts, setCounts] = React.useState({undo: 0, cancel: 0, dismissed: 0, expired: 0})
  const bump = (key: keyof typeof counts) => setCounts(value => ({...value, [key]: value[key] + 1}))
  React.useEffect(() => {
    const persistent = {duration: Infinity}
    const commands = {
      save: () => toast.success("Replay saved", { ...persistent, id: "save", testId: "save",
        description: "Historical data is ready.", closeButton: false,
        action: { label: "Undo", onClick: event => {
          if (counts.undo === 0) event.preventDefault()
          bump("undo")
        }} }),
      warn: () => toast.warning("Delayed data", { ...persistent, id: "warning", testId: "warning",
        description: "The source has not responded.", cancel: {label: "Cancel", onClick: () => bump("cancel")} }),
      fail: () => toast.error("Order rejected", { ...persistent, id: "error", testId: "error",
        description: "The market is closed.", onDismiss: () => bump("dismissed") }),
      update: () => toast.warning("Delayed data", { ...persistent, id: "warning",
        description: "Several updates are taking longer than expected. Check the source before running the replay again." }),
      place: () => {
        toast.info("Top left", {...persistent, id:"left", testId:"left", position:"top-left", description:"An information toast."})
        toast.error("Top center", {...persistent, id:"center", testId:"center", position:"top-center", description:"A separate stack."})
        toast.success("Bottom right", {...persistent, id:"right", testId:"right", description:"The default stack."})
      },
      swipe: () => toast.info("Swipe to dismiss", {...persistent, id: "swipe", testId: "swipe",
        description: "Drag the card to the right.", onDismiss: () => bump("dismissed")}),
      dismiss: () => toast.dismiss("loading"),
      timeout: () => toast.info("Expiring soon", { id: "timed", testId: "timed",
        duration: 1300, onAutoClose: () => bump("expired") }),
      loading: () => toast.loading("Importing prices", { ...persistent, id: "loading", testId: "loading" }),
      loaded: () => toast.success("Prices imported", { ...persistent, id: "loading" }),
    }
    ;(window as any).sonnerDemo = (name: keyof typeof commands) => { commands[name]() }
    ;(window as any).sonnerAllowUndoDismiss = () => {
      toast.success("Replay saved", { ...persistent, id: "save",
        action: { label: "Undo", onClick: () => bump("undo") } })
    }
  }, [])
  return <>
    <main style={{padding: 24}}>
      <Button variant="outline" data-testid="outside">Outside control</Button>
      <output data-testid="state" hidden>{JSON.stringify(counts)}</output>
    </main>
    <Toaster visibleToasts={2} closeButton richColors={placement} dir={placement ? "rtl" : "ltr"} />
  </>
}
createRoot(document.getElementById("root")!).render(
  <ThemeProvider attribute="class" defaultTheme={mode} enableSystem={false} storageKey="sonner-reference">
    <Scene />
  </ThemeProvider>
)
