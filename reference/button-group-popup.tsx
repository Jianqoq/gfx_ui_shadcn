import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { ButtonGroup } from "./generated/components/button-group"
import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger } from "./generated/components/dropdown-menu"
import { Popover, PopoverContent, PopoverTrigger } from "./generated/components/popover"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")
const orientation = query.get("orientation") === "vertical" ? "vertical" : "horizontal"

function Action({ name }: { name: string }) {
  return <Button data-member={name} variant="outline">{name}</Button>
}
function Scene() {
  const [result, setResult] = React.useState("")
  return <main style={{display: "flex", flexDirection: "column", alignItems: "start", gap: 12, padding: 20}}>
    <ButtonGroup data-group="popover" orientation={orientation}>
      <Action name="Prev"/>
      <Popover>
        <PopoverTrigger data-member="Details" render={<Button variant="outline"/>}>Details</PopoverTrigger>
        <PopoverContent data-popup="details" align="start"><Button variant="outline">Inside</Button></PopoverContent>
      </Popover>
      <Action name="Next"/>
    </ButtonGroup>
    <ButtonGroup data-group="menu" orientation={orientation}>
      <Action name="Follow"/>
      <DropdownMenu>
        <DropdownMenuTrigger data-member="Menu" render={<Button variant="outline"/>}>Menu</DropdownMenuTrigger>
        <DropdownMenuContent data-popup="menu" className="w-32">
          <DropdownMenuGroup>
            <DropdownMenuItem onClick={() => setResult("Profile")}>Profile</DropdownMenuItem>
            <DropdownMenuItem onClick={() => setResult("Settings")}>Settings</DropdownMenuItem>
          </DropdownMenuGroup>
        </DropdownMenuContent>
      </DropdownMenu>
    </ButtonGroup>
    <ButtonGroup data-group="bare" orientation={orientation}>
      <Action name="Prev"/>
      <Popover>
        <PopoverTrigger data-member="Bare">Bare</PopoverTrigger>
        <PopoverContent data-popup="bare" align="start"><Button variant="outline">Inside</Button></PopoverContent>
      </Popover>
    </ButtonGroup>
    <ButtonGroup data-group="disabled" orientation={orientation}>
      <Popover>
        <PopoverTrigger data-member="Locked" disabled render={<Button variant="outline"/>}>Locked</PopoverTrigger>
        <PopoverContent>Unavailable</PopoverContent>
      </Popover>
      <Action name="End"/>
    </ButtonGroup>
    <output data-result style={{position: "absolute", left: 350, top: 20}}>{result}</output>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
