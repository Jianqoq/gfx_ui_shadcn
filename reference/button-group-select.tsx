import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { ButtonGroup } from "./generated/components/button-group"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")
const orientation = query.get("orientation") === "vertical" ? "vertical" : "horizontal"

function Choice({ name, fixed = false, small = false }: { name?: string, fixed?: boolean, small?: boolean }) {
  return <Select name={name} defaultValue="usd" items={[{ value: "usd", label: "USD" }, { value: "eur", label: "EUR" }]}>
    <SelectTrigger data-member={name ?? "choice"} className={fixed ? "w-32" : undefined} size={small ? "sm" : "default"}>
      <SelectValue/>
    </SelectTrigger>
    <SelectContent alignItemWithTrigger={false}>
      <SelectItem value="usd">USD</SelectItem>
      <SelectItem value="eur">EUR</SelectItem>
    </SelectContent>
  </Select>
}

function Action({ name }: { name: string }) {
  return <Button variant="outline" data-member={name}>{name}</Button>
}

function Scene() {
  return <form style={{ display: "flex", flexDirection: "column", alignItems: "start", gap: 12, padding: 20 }}>
    <ButtonGroup data-group="first" orientation={orientation}><Choice/><Action name="Next"/></ButtonGroup>
    <ButtonGroup data-group="middle" orientation={orientation}><Action name="Prev"/><Choice name="middle" small/><Action name="Next"/></ButtonGroup>
    <ButtonGroup data-group="last" orientation={orientation}><Action name="Prev"/><Choice name="last" fixed/></ButtonGroup>
    <ButtonGroup data-group="single" orientation={orientation}><Choice name="single" small/></ButtonGroup>
    <ButtonGroup data-group="pair" orientation={orientation}><Choice name="pair-first" fixed/><Choice name="pair-last"/></ButtonGroup>
  </form>
}

createRoot(document.getElementById("root")!).render(<Scene />)
