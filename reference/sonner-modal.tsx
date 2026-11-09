import * as React from "react"
import {createRoot} from "react-dom/client"
import {Dialog,DialogContent,DialogTitle,DialogDescription} from "./generated/components/dialog"
import {Toaster} from "./generated/components/sonner"
import {toast} from "sonner"
import {THEMES} from "../upstream/themes"
import "./generated/reference.css"

const mode = new URLSearchParams(location.search).get("mode") ?? "light"
document.documentElement.classList.toggle("dark", mode === "dark")
for (const [key,value] of Object.entries(THEMES.find(theme=>theme.name==="neutral")!.cssVars![mode])) {
  document.documentElement.style.setProperty("--"+key,value)
}
window.copied = 0
createRoot(document.getElementById("root")!).render(<>
  <button>Background action</button>
  <Dialog defaultOpen><DialogContent>
    <DialogTitle>Chart settings</DialogTitle>
    <DialogDescription>Global notification while the dialog remains open.</DialogDescription>
    <button onClick={()=>toast.message("Cannot save chart settings",{
      description:"disk full",duration:Infinity,closeButton:true,
      action:{label:"Copy",onClick:event=>{event.preventDefault();window.copied++}},
    })}>Save chart settings</button>
  </DialogContent></Dialog>
  <Toaster position="top-center" theme={mode}/>
</>)
