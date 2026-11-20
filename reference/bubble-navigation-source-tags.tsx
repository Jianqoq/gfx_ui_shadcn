import * as React from "react"
import { createRoot } from "react-dom/client"
import { Bubble, BubbleContent, BubbleReactions } from "./generated/components/bubble"
import {
  NavigationMenu, NavigationMenuItem, NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger,
} from "./generated/components/navigation-menu"
import { PaginationLink, PaginationNext, PaginationPrevious } from "./generated/components/pagination"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")

type Phase = "initial" | "disabled" | "css-hidden" | "custom" | "restored"

function Probe({ id, children }: { id: string; children: React.ReactNode }) {
  return <Bubble style={{ width: 200, height: 54 }}>
    <BubbleContent>{id}</BubbleContent>
    <BubbleReactions data-probe={id}>{children}</BubbleReactions>
  </Bubble>
}

function Scene() {
  const [phase, setPhase] = React.useState<Phase>("initial")
  React.useLayoutEffect(() => {
    const apply = (event: Event) => setPhase((event as CustomEvent<Phase>).detail)
    window.addEventListener("change-navigation-phase", apply)
    return () => window.removeEventListener("change-navigation-phase", apply)
  }, [])
  const disabled = phase === "disabled"
  const custom = phase === "custom"
  const display = phase === "css-hidden" ? { display: "none" as const } : undefined
  return <main data-phase={phase} style={{ padding: 16, display: "grid", gridTemplateColumns: "repeat(2, 224px)", gap: 30 }}>
    <Probe id="trigger">
      <NavigationMenu>
        <NavigationMenuList><NavigationMenuItem value="workspace">
          <NavigationMenuTrigger data-control
            disabled={disabled}
            nativeButton={!custom}
            render={custom ? <span /> : undefined}
            style={display}
          >Workspace</NavigationMenuTrigger>
        </NavigationMenuItem></NavigationMenuList>
      </NavigationMenu>
    </Probe>
    <Probe id="nav-link">
      <NavigationMenu>
        <NavigationMenuList><NavigationMenuItem value="help">
          <NavigationMenuLink data-control href="#help" style={display}>Help</NavigationMenuLink>
        </NavigationMenuItem></NavigationMenuList>
      </NavigationMenu>
    </Probe>
    <Probe id="page"><PaginationLink data-control href="#2" isActive={disabled} style={display}>2</PaginationLink></Probe>
    <Probe id="previous"><PaginationPrevious data-control href="#1" style={display} /></Probe>
    <Probe id="next"><PaginationNext data-control href="#3" style={display} /></Probe>
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
