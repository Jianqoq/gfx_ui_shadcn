import { createRoot } from "react-dom/client"
import { createPortal, flushSync } from "react-dom"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "./generated/components/dialog"
import { Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from "./generated/components/sheet"
import { AlertDialog, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader,
  AlertDialogMedia, AlertDialogTitle } from "./generated/components/alert-dialog"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const cases = {
  dialog: [Dialog, DialogContent, DialogHeader, DialogTitle, DialogDescription, DialogFooter],
  sheet: [Sheet, SheetContent, SheetHeader, SheetTitle, SheetDescription, SheetFooter],
  alert: [AlertDialog, AlertDialogContent, AlertDialogHeader, AlertDialogTitle, AlertDialogDescription, AlertDialogFooter]
} as const
const kind = params.get("kind") as keyof typeof cases
const [Root, Content, Header, Title, Description, Footer] = cases[kind]
const tree = createRoot(document.getElementById("root")!)
const portal = document.body.appendChild(document.createElement("aside"))

function example(media: string, variant: string) {
  const attrs = kind === "sheet" ? { side: variant } : kind === "alert" ? { size: variant } : {}
  const custom = <span data-testid="media" data-slot="alert-dialog-media" hidden />
  return <Root defaultOpen>
    <Content data-testid="popup" {...attrs}>
      <Header data-testid="header">
        {media === "native" && <AlertDialogMedia data-testid="media" />}
        {media === "removed" && <AlertDialogMedia data-testid="media" data-slot={undefined} />}
        {media === "custom" && <div>{custom}</div>}
        {media === "portal" && createPortal(custom, portal)}
        <Title data-testid="title">Review result</Title>
        <Description data-testid="description">Saved locally</Description>
      </Header>
      {media === "sibling" && custom}
      <Footer data-testid="footer"><button>OK</button></Footer>
    </Content>
  </Root>
}
Object.assign(window, {
  renderCase: (media: string, variant: string) => flushSync(() => tree.render(example(media, variant)))
})
tree.render(example("none", kind === "sheet" ? "right" : "default"))
