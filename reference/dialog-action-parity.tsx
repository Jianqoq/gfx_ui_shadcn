import { useRef, useState, type MouseEvent } from "react"
import { createRoot } from "react-dom/client"
import { Button, buttonVariants } from "./generated/components/button"
import { Dialog, DialogClose, DialogContent, DialogTitle, DialogTrigger } from "./generated/components/dialog"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const kind = params.get("kind")
const actionClass = params.get("custom") === "true" ? "archive-action" : undefined
const nonNative = kind === "rendered" || kind === "stacked"
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")

type PreventableClick = MouseEvent<HTMLElement> & { preventBaseUIHandler(): void }

function renderAction(label: string, observe: () => void) {
  if (kind === "button" || kind === "content") {
    return <Button className={actionClass} onClick={observe}>{kind === "content" ? <span>{label}</span> : label}</Button>
  }
  if (kind === "stacked") {
    return <Button nativeButton={false} render={<div />}><span>{label}</span></Button>
  }
  if (kind === "rendered") {
    return <div className={buttonVariants({ className: actionClass })}>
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
    <style>{`
      .archive-action { height: 42px; padding-inline: 32px; background-color: rgb(19, 101, 142); color: white; }
      .archive-action[aria-expanded=true] { background-color: rgb(106, 65, 167); }
    `}</style>
    <Dialog modal={false} open={open} onOpenChange={next => {
      record(next ? "trigger" : "close")
      setOpen(next)
    }}>
      <DialogTrigger data-testid="trigger" nativeButton={!nonNative}
        render={renderAction("Archive file", () => record("render-trigger"))} onClick={(event: PreventableClick) => {
          record("authored-trigger")
          if (!triggerAttempted.current) {
            triggerAttempted.current = true
            event.preventBaseUIHandler()
          }
        }} />
      <DialogContent data-testid="popup" showCloseButton={false}>
        <DialogTitle>Archive file</DialogTitle>
        <DialogClose data-testid="close" nativeButton={!nonNative}
          render={renderAction("Close archive", () => record("render-close"))} onClick={(event: PreventableClick) => {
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
