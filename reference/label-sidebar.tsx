import {createRoot} from "react-dom/client";
import {Ellipsis, Plus} from "lucide-react";
import {Label} from "./generated/components/label";
import {
  Sidebar, SidebarProvider, SidebarRail, SidebarTrigger, SidebarGroupAction,
  SidebarMenu, SidebarMenuAction, SidebarMenuButton, SidebarMenuItem, SidebarMenuSubButton, useSidebar,
} from "./generated/components/sidebar";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";

const params = new URLSearchParams(location.search);
const style = params.get("style") ?? "nova";
const mode = params.get("mode") ?? "light";
document.documentElement.classList.add("style-" + style);
if (mode === "dark") document.documentElement.classList.add("dark");
for (const [key, value] of Object.entries(THEMES.find(theme => theme.name === "neutral")!.cssVars![mode])) {
  document.documentElement.style.setProperty("--" + key, value);
}

function caption(id: string, text: string, control?: React.ReactNode) {
  return <Label htmlFor={control ? undefined : id}><span data-caption={id}>{text}</span>{control}</Label>;
}
const count: Record<string, number> = {};
Object.assign(window, {sidebarLabelCount: count});
function activate(id: string) {
  return () => { count[id] = (count[id] ?? 0) + 1; };
}

function Controls() {
  const {open} = useSidebar();
  return <main className="flex flex-col gap-3 p-6 w-80">
    <div className="relative h-8">{caption("group", "Add project")}
      <SidebarGroupAction id="group" onClick={activate("group")}><Plus /></SidebarGroupAction>
    </div>
    <SidebarMenu><SidebarMenuItem className="h-8">{caption("menu", "Project options",
      <SidebarMenuAction id="menu" onClick={activate("menu")} showOnHover><Ellipsis /></SidebarMenuAction>
    )}</SidebarMenuItem></SidebarMenu>
    <div className="relative h-8">{caption("authored", "Archive caption")}
      <SidebarGroupAction id="authored" aria-label="Archive projects"
        onClick={activate("authored")}><Plus /></SidebarGroupAction>
    </div>
    <div className="relative h-8">{caption("disabled", "Disabled action")}
      <SidebarGroupAction id="disabled" disabled onClick={activate("disabled")}><Plus /></SidebarGroupAction>
    </div>
    <div className="relative h-8">{caption("fieldset", "FieldSet action",
      <fieldset disabled><SidebarGroupAction id="fieldset" onClick={activate("fieldset")}><Plus /></SidebarGroupAction></fieldset>
    )}</div>
    <div className="flex gap-2 items-center">{caption("primary", "Project settings")}
      <SidebarMenuButton id="primary" className="w-auto" tooltip="Settings help"
        onClick={activate("primary")}>Settings</SidebarMenuButton>
    </div>
    <div className="flex gap-2 items-center">{caption("primary-link", "Page caption")}
      <SidebarMenuButton id="primary-link" className="w-auto" render={<a href="#page" />}
        onClick={activate("primary-link")}>Project page</SidebarMenuButton>
    </div>
    <div className="flex gap-2 items-center">{caption("sub-link", "Child caption")}
      <SidebarMenuSubButton id="sub-link" href="#child"
        onClick={activate("sub-link")}>Child page</SidebarMenuSubButton>
    </div>
    <div className="flex gap-2 items-center">{caption("trigger", "Toggle projects")}
      <SidebarTrigger id="trigger" onClick={activate("trigger")} />
    </div>
    <output hidden data-open={open} />
  </main>;
}

createRoot(document.getElementById("root")!).render(
  <SidebarProvider style={{height:"100svh"}}>
    <Sidebar collapsible="icon">{caption("rail", "Sidebar rail")}<SidebarRail id="rail" /></Sidebar>
    <Controls />
  </SidebarProvider>
);
