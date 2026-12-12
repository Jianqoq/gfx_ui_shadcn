import { createRoot } from "react-dom/client"
import * as D from "./generated/components/dropdown-menu"
import * as C from "./generated/components/context-menu"
import * as B from "./generated/components/menubar"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const log: string[] = []
Object.assign(window, { log })
const kind = params.get("kind")
const [Root, Trigger, Content, Item, Checkbox, Group, Radio, Sub, More, Panel] =
  kind === "context" ? [C.ContextMenu, C.ContextMenuTrigger, C.ContextMenuContent, C.ContextMenuItem, C.ContextMenuCheckboxItem, C.ContextMenuRadioGroup, C.ContextMenuRadioItem, C.ContextMenuSub, C.ContextMenuSubTrigger, C.ContextMenuSubContent] :
  kind === "bar" ? [B.MenubarMenu, B.MenubarTrigger, B.MenubarContent, B.MenubarItem, B.MenubarCheckboxItem, B.MenubarRadioGroup, B.MenubarRadioItem, B.MenubarSub, B.MenubarSubTrigger, B.MenubarSubContent] :
  [D.DropdownMenu, D.DropdownMenuTrigger, D.DropdownMenuContent, D.DropdownMenuItem, D.DropdownMenuCheckboxItem, D.DropdownMenuRadioGroup, D.DropdownMenuRadioItem, D.DropdownMenuSub, D.DropdownMenuSubTrigger, D.DropdownMenuSubContent]

let block = true, blockGrid = true
const menu = <Root onOpenChange={(open, event) => {
  if (!open) log.push("root:false:" + event.reason)
}}>
  <Trigger data-testid="trigger">Actions</Trigger>
  <Content data-testid="menu">
    <Item data-testid="command" onClick={e => {
      log.push("command-press")
      if (block) {
        block = false
        e.preventBaseUIHandler()
      }
    }}>Save</Item>
    <Item data-testid="hidden" style={{display: "none"}}>Show guides</Item>
    <Checkbox data-testid="grid" onClick={e => {
      log.push("grid-press")
      if (blockGrid) {
        blockGrid = false
        e.preventBaseUIHandler()
      } else e.preventDefault()
    }} onCheckedChange={value => log.push("grid:" + value)}>Show grid</Checkbox>
    <Group defaultValue="name" data-testid="sort" onValueChange={v => log.push("sort:" + v)}>
      {["name", "date"].map(id =>
        <Radio key={id} data-testid={id} value={id} onClick={() => log.push("press:" + id)}>{id}</Radio>
      )}
    </Group>
    <Group data-testid="locked" disabled defaultValue="red">
      <Radio data-testid="red" value="red" onClick={() => log.push("locked")}>Red</Radio>
    </Group>
    <Item data-testid="remove" inset variant="destructive" disabled>Remove</Item>
    <Checkbox data-testid="reject" closeOnClick onCheckedChange={(_, event) => {
      log.push("rejected")
      event.cancel()
    }}>Show labels</Checkbox>
    <Sub>
      <More data-testid="more">More</More>
      <Panel><Item data-testid="nested">Nested</Item></Panel>
    </Sub>
  </Content>
</Root>
createRoot(document.getElementById("root")!).render(kind === "bar" ? <B.Menubar>{menu}</B.Menubar> : menu)
