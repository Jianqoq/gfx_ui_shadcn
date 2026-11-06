import * as React from "react"
import { createRoot } from "react-dom/client"
import { Ellipsis, FolderOpen, LayoutDashboard, Plus, Settings } from "lucide-react"
import { Button } from "./generated/components/button"
import { TooltipProvider } from "./generated/components/tooltip"
import {
  Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupAction, SidebarGroupContent,
  SidebarGroupLabel, SidebarHeader, SidebarInput, SidebarInset, SidebarMenu, SidebarMenuAction,
  SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarMenuSkeleton, SidebarMenuSub,
  SidebarMenuSubButton, SidebarMenuSubItem, SidebarProvider, SidebarRail, SidebarSeparator,
  SidebarTrigger, useSidebar,
} from "./generated/components/sidebar"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
const mode = params.get("mode") ?? "light"
const scene = params.get("scene") ?? "icon"
const right = scene === "offcanvas"
const inline = scene === "inline"
const variant = scene === "inset" || scene === "floating" ? scene : "sidebar"
const collapsible = inline ? "none" : right ? "offcanvas" : "icon"
document.documentElement.classList.add("style-" + style)
if (mode === "dark") document.documentElement.classList.add("dark")
for (const [key, value] of Object.entries(THEMES.find(value => value.name === "neutral")!.cssVars![mode])) {
  document.documentElement.style.setProperty("--" + key, value)
}

function Panel({ onAction }: { onAction: () => void }) {
  return <Sidebar side={right ? "right" : "left"} variant={variant} collapsible={collapsible}>
    <SidebarHeader data-testid="header">
      <div style={{ height: 28, display: "flex", alignItems: "center", fontWeight: 600 }}>Workspace</div>
      <SidebarInput data-testid="filter" aria-label="Find projects" placeholder="Find projects" />
    </SidebarHeader>
    <SidebarSeparator data-testid="separator" />
    <SidebarContent data-testid="scroll">
      <SidebarGroup>
        <SidebarGroupLabel data-testid="group-label">Navigation</SidebarGroupLabel>
        <SidebarGroupAction aria-label="Add project" data-testid="add"><Plus /></SidebarGroupAction>
        <SidebarGroupContent>
          <SidebarMenu>
            <SidebarMenuItem>
              <SidebarMenuButton isActive tooltip="Open overview" data-testid="overview"><LayoutDashboard /><span>Overview</span></SidebarMenuButton>
              <SidebarMenuAction showOnHover aria-label="Overview actions" data-testid="actions" onClick={onAction}><Ellipsis /></SidebarMenuAction>
            </SidebarMenuItem>
            <SidebarMenuItem>
              <SidebarMenuButton size="sm" variant="outline" data-testid="projects"><FolderOpen /><span>Projects</span></SidebarMenuButton>
              <SidebarMenuBadge data-testid="badge">12</SidebarMenuBadge>
              <SidebarMenuSub data-testid="submenu">
                <SidebarMenuSubItem>
                  <SidebarMenuSubButton href="#recent" isActive data-testid="recent"><span>Recent projects</span></SidebarMenuSubButton>
                </SidebarMenuSubItem>
              </SidebarMenuSub>
            </SidebarMenuItem>
            <SidebarMenuItem>
              <SidebarMenuButton size="lg" data-testid="settings" disabled><Settings /><span>Settings</span></SidebarMenuButton>
            </SidebarMenuItem>
            <SidebarMenuItem><SidebarMenuSkeleton showIcon /></SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroupContent>
      </SidebarGroup>
      <div style={{ height: 380, flexShrink: 0, padding: 8 }}><span data-testid="scroll-mark">Projects archive</span></div>
    </SidebarContent>
    <SidebarFooter data-testid="footer">
      <div style={{ height: 24, display: "flex", alignItems: "center" }}>Signed in</div>
    </SidebarFooter>
    {!inline && <SidebarRail data-testid="rail" />}
  </Sidebar>
}

function Main({ actions }: { actions: number }) {
  const { open, openMobile, isMobile } = useSidebar()
  return <SidebarInset data-testid="main">
    <div style={{display: "flex", alignItems: "center", padding: 16, gap: 12}}>
      <SidebarTrigger data-testid="toggle" />
      <strong style={{fontSize: 20, lineHeight: "28px", fontWeight: 600}}>Projects</strong>
    </div>
    <div style={{padding: "0 16px", display: "flex", alignItems: "flex-start"}}>
      <Button variant="outline" data-testid="outside">Outside action</Button>
    </div>
    <output hidden data-testid="values">{JSON.stringify({open, openMobile, isMobile, actions})}</output>
  </SidebarInset>
}
function Scene() {
  const [actions, setActions] = React.useState(0)
  const panel = <Panel onAction={() => setActions(n => n + 1)} />
  return <TooltipProvider delay={0} closeDelay={0}>
    <style>{`
      :root * { transition-duration: 0s !important; animation: none !important }
      [data-sidebar="menu-skeleton-text"] { max-width: 65% !important }
    `}</style>
    <SidebarProvider style={{height: "100svh", ...(inline ? {"--sidebar-width": "220px"} : {})} as React.CSSProperties}>
      {right ? <><Main actions={actions} />{panel}</> : <>{panel}<Main actions={actions} /></>}
    </SidebarProvider>
  </TooltipProvider>
}
createRoot(document.getElementById("root")!).render(<Scene />)
