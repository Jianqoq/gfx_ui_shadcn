import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import { Button } from "./generated/components/button"
import {
  NavigationMenu, NavigationMenuContent, NavigationMenuIndicator, NavigationMenuItem,
  NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger, navigationMenuTriggerStyle,
} from "./generated/components/navigation-menu"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const rtl = params.get("direction") === "rtl"
const vertical = params.get("orientation") === "vertical"
const edge = params.get("edge") === "true"
const controlledFocus = params.has("controlled-focus")
const events: string[] = []
Object.assign(window, { navigationMenuEvents: events })
function route(event: React.MouseEvent, path: string) {
  event.preventDefault()
  events.push(path)
}

function Scene() {
  const [wide, setWide] = React.useState(false)
  const [committed, setCommitted] = React.useState<string | null>(null)
  const pending = React.useRef<string | null | undefined>(undefined)
  React.useEffect(() => {
    if (controlledFocus) Object.assign(window, { commitNavigationValue: () => {
      if (pending.current !== undefined) setCommitted(pending.current)
      pending.current = undefined
    } })
  }, [])
  React.useEffect(() => { Object.assign(window, { growNavigationMenu: () => setWide(true) }) }, [])
  return (
    <DirectionProvider direction={rtl ? "rtl" : "ltr"}>
      <div style={{ position: "absolute", inset: 0, background: "var(--background)" }}>
        <Button variant="outline" data-testid="before" style={{ position: "absolute", left: 24, top: 12 }}
          onClick={() => events.push("before")}>Before</Button>
        <NavigationMenu aria-label="Workspace" data-testid="nav" orientation={vertical ? "vertical" : "horizontal"}
          style={{ position: "absolute", left: edge ? 260 : 24, top: 68 }}
          {...(controlledFocus ? { value: committed } : {})}
          onValueChange={(next: string | null, details) => {
            if (controlledFocus) pending.current = next
            events.push((next ?? "-") + ":" + details.reason)
          }}>
          <NavigationMenuList data-testid="list" style={vertical ? { flexDirection: "column", alignItems: "stretch" } : {}}>
            <NavigationMenuItem value="explore" data-testid="explore-item">
              <NavigationMenuTrigger data-testid="explore">Explore</NavigationMenuTrigger>
              <NavigationMenuIndicator data-testid="indicator" style={{ position: "absolute", width: "100%" }} />
              <NavigationMenuContent data-testid="explore-content" style={{ width: wide ? 276 : 220 }}>
                <NavigationMenuLink href="/overview" data-testid="overview"
                  onClick={(e) => route(e, "/overview")}>Overview</NavigationMenuLink>
                <NavigationMenuLink href="/details" closeOnClick data-testid="details"
                  onClick={(e) => route(e, "/details")}>Details</NavigationMenuLink>
                {wide && <span hidden />}
              </NavigationMenuContent>
            </NavigationMenuItem>
            <NavigationMenuItem value="guides" data-testid="guides-item">
              <NavigationMenuTrigger data-testid="guides">Guides</NavigationMenuTrigger>
              <NavigationMenuContent keepMounted data-testid="guides-content" style={{ width: edge ? 300 : 260 }}>
                <NavigationMenuLink href="/start" data-testid="start"
                  onClick={(e) => route(e, "/start")}>Quick start</NavigationMenuLink>
                <NavigationMenuLink href="/releases" active data-testid="releases"
                  onClick={(e) => route(e, "/releases")}>Release notes</NavigationMenuLink>
                <NavigationMenuLink href="/examples" closeOnClick data-testid="examples"
                  onClick={(e) => route(e, "/examples")}>Examples</NavigationMenuLink>
              </NavigationMenuContent>
            </NavigationMenuItem>
            <NavigationMenuItem value="disabled" data-testid="disabled-item">
              <NavigationMenuTrigger disabled data-testid="disabled">Disabled</NavigationMenuTrigger>
            </NavigationMenuItem>
            <NavigationMenuItem value="docs" data-testid="docs-item">
              <NavigationMenuLink href="/docs" className={navigationMenuTriggerStyle()} data-testid="docs"
                onClick={(e) => route(e, "/docs")}>Docs</NavigationMenuLink>
            </NavigationMenuItem>
          </NavigationMenuList>
        </NavigationMenu>
        <Button variant="outline" data-testid="after" style={{ position: "absolute", left: edge ? 190 : 470, top: 68 }}
          onClick={() => events.push("after")}>After</Button>
      </div>
    </DirectionProvider>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
