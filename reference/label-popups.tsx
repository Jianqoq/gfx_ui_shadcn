import {createRoot} from "react-dom/client";
import {Dialog, DialogTrigger, DialogContent, DialogTitle, DialogClose} from "./generated/components/dialog";
import {Combobox, ComboboxTrigger, ComboboxInput, ComboboxContent, ComboboxList, ComboboxItem} from "./generated/components/combobox";
import {NavigationMenu, NavigationMenuList, NavigationMenuItem, NavigationMenuTrigger, NavigationMenuContent, NavigationMenuLink} from "./generated/components/navigation-menu";
import {Attachment, AttachmentTitle, AttachmentTrigger} from "./generated/components/attachment";
import {Label} from "./generated/components/label";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";

const query = new URLSearchParams(location.search);
const style = query.get("style") ?? "nova";
const mode = query.get("mode") ?? "light";
const appearance = "style-" + style + (mode === "dark" ? " dark" : "");
const vars = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode];
const theme = Object.fromEntries(Object.entries(vars).map(([key, value]) => ["--" + key, value]));
const clicks: Record<string, number> = {};
Object.assign(window, {labelPopupClicks: clicks});

function props(id: string) {
  return {id, onClick: () => { clicks[id] = (clicks[id] ?? 0) + 1; }};
}

function caption(id: string) {
  return <Label htmlFor={id} data-testid={id}>Label for {id}</Label>;
}

createRoot(document.getElementById("root")!).render(
  <main className={appearance + " flex flex-col gap-4"} style={{...theme,width:600,height:520,padding:24,
    background:"var(--background)",color:"var(--foreground)"}}>
    <div>{caption("dialog-open")}
      <Dialog>
        <DialogTrigger {...props("dialog-open")}>Open dialog</DialogTrigger>
        <DialogContent showCloseButton={false}>
          <DialogTitle>Details</DialogTitle>
          {caption("dialog-close")} <DialogClose {...props("dialog-close")}>Close dialog</DialogClose>
        </DialogContent>
      </Dialog>
    </div>
    <div>{caption("dialog-generic")}
      <Dialog>
        <DialogTrigger {...props("dialog-generic")} render={<div/>} nativeButton={false}>Generic dialog</DialogTrigger>
        <DialogContent><DialogTitle>Generic details</DialogTitle></DialogContent>
      </Dialog>
    </div>
    <div>{caption("combobox")}
      <Combobox items={["One","Two"]}>
        <ComboboxInput id="combobox-input" placeholder="Filter" showTrigger={false}/>
        <ComboboxTrigger {...props("combobox")}>Choose</ComboboxTrigger>
        <ComboboxContent><ComboboxList>{(item: string) =>
          <ComboboxItem key={item} value={item}>{item}</ComboboxItem>}</ComboboxList></ComboboxContent>
      </Combobox>
    </div>
    <div>{caption("combobox-popup")}
      <Combobox items={["One","Two"]}>
        <ComboboxTrigger {...props("combobox-popup")}>Choose in popup</ComboboxTrigger>
        <ComboboxContent>
          <ComboboxInput id="combobox-popup-input" placeholder="Filter" showTrigger={false}/>
          <ComboboxList>{(item: string) => <ComboboxItem key={item} value={item}>{item}</ComboboxItem>}</ComboboxList>
        </ComboboxContent>
      </Combobox>
    </div>
    <div>{caption("navigation")}
      <NavigationMenu delay={0}><NavigationMenuList><NavigationMenuItem value="one">
        <NavigationMenuTrigger {...props("navigation")}>Navigate</NavigationMenuTrigger>
        <NavigationMenuContent><NavigationMenuLink href="#end">Destination</NavigationMenuLink></NavigationMenuContent>
      </NavigationMenuItem></NavigationMenuList></NavigationMenu>
    </div>
    <div>{caption("attachment")}
      <Attachment><AttachmentTitle>File</AttachmentTitle><AttachmentTrigger {...props("attachment")}/></Attachment>
    </div>
    <div>{caption("anchor")}<a {...props("anchor")} href="#end" onClick={event => { event.preventDefault(); props("anchor").onClick(); }}>Anchor</a></div>
    <div id="end"/>
  </main>
);
