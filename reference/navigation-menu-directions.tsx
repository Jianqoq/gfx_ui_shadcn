import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import {
  NavigationMenu, NavigationMenuContent, NavigationMenuItem,
  NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger,
} from "./generated/components/navigation-menu"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const vertical = params.get("orientation") === "vertical"

function Scene() {
  const [triggerDirection, setTriggerDirection] = React.useState<"ltr" | "rtl">(
    vertical ? "rtl" : "ltr",
  )
  React.useEffect(() => {
    Object.assign(window, {
      flipNavigationDirection: () => setTriggerDirection(direction => direction === "rtl" ? "ltr" : "rtl"),
    })
  }, [])

  return (
    <NavigationMenu orientation={vertical ? "vertical" : "horizontal"}
      style={{ position: "absolute", left: 24, top: 68 }}>
      <DirectionProvider direction="rtl">
        <NavigationMenuList style={vertical ? { flexDirection: "column", alignItems: "stretch" } : {}}>
          <DirectionProvider direction="rtl">
            <NavigationMenuItem value="explore">
              <DirectionProvider direction={triggerDirection}>
                <NavigationMenuTrigger data-testid="explore">Explore</NavigationMenuTrigger>
              </DirectionProvider>
              <NavigationMenuContent style={{ width: 220 }}>
                <NavigationMenuLink href="/overview" data-testid="overview">Overview</NavigationMenuLink>
                <NavigationMenuLink href="/details" data-testid="details">Details</NavigationMenuLink>
              </NavigationMenuContent>
            </NavigationMenuItem>
          </DirectionProvider>
          <NavigationMenuItem value="guides">
            <NavigationMenuTrigger data-testid="guides">Guides</NavigationMenuTrigger>
            <NavigationMenuContent>
              <NavigationMenuLink href="/guide">Quick start</NavigationMenuLink>
            </NavigationMenuContent>
          </NavigationMenuItem>
        </NavigationMenuList>
      </DirectionProvider>
    </NavigationMenu>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
