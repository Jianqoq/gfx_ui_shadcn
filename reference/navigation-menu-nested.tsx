import type { MouseEvent } from "react"
import { createRoot } from "react-dom/client"
import {
  NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink,
  NavigationMenuList, NavigationMenuTrigger,
} from "./generated/components/navigation-menu"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const events: string[] = []
Object.assign(window, { nestedNavigationEvents: events })

function record(owner: string, value: unknown, details: { reason: string, cancel: () => void }) {
  events.push(`${owner}:${value ?? "-"}:${details.reason}`)
  if (params.get("cancel") === owner && details.reason === "link-press") details.cancel()
}

function route(event: MouseEvent, destination: string) {
  event.preventDefault()
  events.push(`link:${destination}`)
}

function NestedMenu() {
  return (
    <NavigationMenu data-testid="nested" aria-label="Sections" orientation="vertical"
      onValueChange={(value, details) => record("nested", value, details)}>
      <NavigationMenuList style={{ flexDirection: "column", alignItems: "stretch" }}>
        <NavigationMenuItem value="versions">
          <NavigationMenuTrigger data-testid="versions">Versions</NavigationMenuTrigger>
          <NavigationMenuContent data-testid="versions-panel" style={{ width: 190 }}>
            <NavigationMenuLink href="/current" data-testid="current"
              onClick={event => route(event, "/current")}>Current version</NavigationMenuLink>
            <NavigationMenuLink href="/history" closeOnClick data-testid="history"
              onClick={event => route(event, "/history")}>Version history</NavigationMenuLink>
          </NavigationMenuContent>
        </NavigationMenuItem>
        <NavigationMenuItem value="settings">
          <NavigationMenuLink href="/settings" data-testid="settings"
            onClick={event => route(event, "/settings")}>Settings</NavigationMenuLink>
        </NavigationMenuItem>
      </NavigationMenuList>
    </NavigationMenu>
  )
}

function Scene() {
  return (
    <main style={{ position: "absolute", inset: 0, padding: 24, background: "var(--background)" }}>
      <NavigationMenu data-testid="primary" aria-label="Workspace"
        onValueChange={(value, details) => record("primary", value, details)}>
        <NavigationMenuList>
          <NavigationMenuItem value="browse">
            <NavigationMenuTrigger data-testid="browse">Browse</NavigationMenuTrigger>
            <NavigationMenuContent data-testid="browse-panel" style={{ width: 245 }}>
              <NavigationMenuLink href="/overview" data-testid="overview"
                onClick={event => route(event, "/overview")}>Overview</NavigationMenuLink>
              <NestedMenu />
              <NavigationMenuLink href="/support" data-testid="support"
                onClick={event => route(event, "/support")}>Support</NavigationMenuLink>
            </NavigationMenuContent>
          </NavigationMenuItem>
          <NavigationMenuItem value="archive">
            <NavigationMenuLink href="/archive" data-testid="archive"
              onClick={event => route(event, "/archive")}>Archive</NavigationMenuLink>
          </NavigationMenuItem>
        </NavigationMenuList>
      </NavigationMenu>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
