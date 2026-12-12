import { useRef, useState, type MouseEvent } from "react"
import { createRoot } from "react-dom/client"
import { buttonVariants } from "./generated/components/button"
import { Dialog, DialogClose, DialogContent, DialogTitle, DialogTrigger } from "./generated/components/dialog"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const authored = params.get("kind") === "rendered"
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")

type PreventableClick = MouseEvent<HTMLElement> & { preventBaseUIHandler(): void }

function renderAction(label: string) {
  if (authored) {
    return <div className={buttonVariants()}>
      <span>{label}</span>
    </div>
  }
  return <button type="button">{label}</button>
}

function Scene() {
  const [open, setOpen] = useState(false)
  const [log, setLog] = useState<string[]>([])
  const triggerAttempted = useRef(false)
  const closeAttempted = useRef(false)
  const record = (entry: string) => setLog(previous => [...previous, entry])
  return <div style={{ width: 540, height: 360, padding: 24, background: "var(--background)" }}>
    <Dialog modal={false} open={open} onOpenChange={next => {
      record(next ? "trigger" : "close")
      setOpen(next)
    }}>
      <DialogTrigger data-testid="trigger" nativeButton={!authored}
        render={renderAction("Archive file")} onClick={(event: PreventableClick) => {
          record("authored-trigger")
          if (!triggerAttempted.current) {
            triggerAttempted.current = true
            event.preventBaseUIHandler()
          }
        }} />
      <DialogContent data-testid="popup" showCloseButton={false}>
        <DialogTitle>Archive file</DialogTitle>
        <DialogClose data-testid="close" nativeButton={!authored}
          render={renderAction("Close archive")} onClick={(event: PreventableClick) => {
            record("authored-close")
            if (!closeAttempted.current) {
              closeAttempted.current = true
              event.preventBaseUIHandler()
            }
          }} />
      </DialogContent>
    </Dialog>
    <output data-testid="actions" hidden>{log.join(",")}</output>
  </div>
}

createRoot(document.getElementById("root")!).render(<Scene />)
