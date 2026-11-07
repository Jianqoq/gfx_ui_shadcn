import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Command, CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem,
  CommandList, CommandSeparator, CommandShortcut } from "./generated/components/command"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const scene = params.get("case") ?? "inline"
const journal: Array<[string, string]> = []
const log = (type: string, value: string) => journal.push([type, value])
const options = [
  ["calendar", "Calendar", ["date"]],
  ["calculator", "Calculator", ["sum"]],
  ["note", "New note", ["memo", "draft"]],
  ["profile", "Profile", ["account"]],
  ["preferences", "Preferences", ["settings"]],
  ["archive-calendar", "Calendar archive", ["recent"]],
] as const

function Palette() {
  const [selected, setSelected] = React.useState("profile")
  const [query, setQuery] = React.useState("")
  const [policy, setPolicy] = React.useState(false)
  const [disabled, setDisabled] = React.useState(true)
  const controlled = scene === "policy"
  React.useEffect(() => {
    Object.assign(window, { commandFixture: { journal, setSelected, setQuery, setPolicy, setDisabled } })
  }, [])
  const item = (i: number, extra?: React.ComponentProps<typeof CommandItem>) => {
    const [value, label, keywords] = options[i]
    return <CommandItem key={value} data-testid={value} value={value} keywords={[...keywords]}
      onSelect={v => log("run", v)} {...extra}>
      {label}{i === 2 && <CommandShortcut data-testid="shortcut">Ctrl N</CommandShortcut>}
    </CommandItem>
  }
  return <Command label="Commands" data-testid="command" loop shouldFilter={!policy}
    disablePointerSelection={policy} vimBindings={!policy}
    value={controlled ? selected : undefined}
    onValueChange={v => { log("select", v); if (!policy) setSelected(v) }}>
    <CommandInput data-testid="input" placeholder="Type a command..."
      value={controlled ? query : undefined} onValueChange={v => { log("search", v); if (!policy) setQuery(v) }} />
    <CommandList data-testid="list">
      <CommandEmpty data-testid="empty">No results found.</CommandEmpty>
      <CommandGroup data-testid="actions" heading="Actions">
        {item(0)}{item(1, { disabled })}{item(2)}
      </CommandGroup>
      <CommandSeparator data-testid="separator" alwaysRender={controlled} />
      <CommandGroup data-testid="settings" heading="Settings">
        {item(3, { "data-checked": "true" } as React.ComponentProps<typeof CommandItem>)}{item(4)}
        {scene === "scroll" && Array.from({length: 14}, (_, i) =>
          <CommandItem key={i} data-testid={"setting-" + i} value={"setting-" + i}
            onSelect={v => log("run", v)}>Setting {i}</CommandItem>)}
      </CommandGroup>
      {item(5)}
      {controlled && <CommandItem data-testid="pinned" value="pinned" forceMount
        onSelect={v => log("run", v)}>Pinned</CommandItem>}
    </CommandList>
  </Command>
}
function App() {
  const [open, setOpen] = React.useState(false)
  if (scene === "dialog") {
    return <>
      <Button data-testid="open" style={{ position: "absolute", left: 24, top: 20 }} onClick={() => setOpen(true)}>
        Open commands
      </Button>
      <CommandDialog title="Run a command" description="Find an action." open={open}
        onOpenChange={setOpen} showCloseButton={params.get("close") === "true"}>
        <Palette />
      </CommandDialog>
    </>
  }
  return <div style={{ position: "absolute", width: 400, left: 24, top: 20 }}><Palette /></div>
}
createRoot(document.getElementById("root")!).render(<App />)
