import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Dialog, DialogTrigger, DialogContent, DialogTitle, DialogClose } from "./generated/components/dialog"
import { AlertDialog, AlertDialogTrigger, AlertDialogContent, AlertDialogTitle, AlertDialogCancel, AlertDialogAction } from "./generated/components/alert-dialog"
import { Sheet, SheetTrigger, SheetContent, SheetTitle, SheetClose } from "./generated/components/sheet"
import { Drawer, DrawerTrigger, DrawerContent, DrawerTitle, DrawerClose } from "./generated/components/drawer"
import { DropdownMenu, DropdownMenuTrigger, DropdownMenuContent, DropdownMenuItem } from "./generated/components/dropdown-menu"
import { Popover, PopoverTrigger, PopoverContent, PopoverTitle } from "./generated/components/popover"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const cases = {
  dialog: [Dialog, DialogTrigger, DialogContent, DialogTitle, DialogClose],
  sheet: [Sheet, SheetTrigger, SheetContent, SheetTitle, SheetClose],
  alert: [AlertDialog, AlertDialogTrigger, AlertDialogContent, AlertDialogTitle, AlertDialogCancel],
  drawer: [Drawer, DrawerTrigger, DrawerContent, DrawerTitle, DrawerClose],
  menu: [DropdownMenu, DropdownMenuTrigger, DropdownMenuContent, DropdownMenuItem, null],
  popover: [Popover, PopoverTrigger, PopoverContent, PopoverTitle, null],
} as const
const kind = params.get("kind") as keyof typeof cases
const [Root, Trigger, Content, Title, Close] = cases[kind]

function Scene() {
  return <Root>
    <Trigger data-testid="first">First</Trigger>
    <Trigger data-testid="second" render={<Button />}>Second</Trigger>
    <Trigger data-testid="disabled" disabled render={<Button />}>Unavailable</Trigger>
    <Trigger data-testid="custom" render={<button data-slot="app-trigger" />}>Custom</Trigger>
    <Trigger data-testid="removed" render={<button data-slot={undefined} />}>Removed</Trigger>
    {kind === "popover" && <PopoverTrigger data-testid="hover" openOnHover delay={0}>Hover</PopoverTrigger>}
    <Content>
      <Title>Confirm</Title>
      {Close && <Close data-testid="close">Close</Close>}
      {Close && <Close data-testid="blocked" disabled render={<Button />}>Blocked</Close>}
      {Close && <Close data-testid="override" render={<button data-slot="app-close" />}>Override</Close>}
      {kind === "alert" && <AlertDialogAction data-testid="action">Confirm</AlertDialogAction>}
    </Content>
  </Root>
}

createRoot(document.getElementById("root")!).render(<Scene />)
