import {createRoot} from "react-dom/client";
import {Accordion, AccordionContent, AccordionItem, AccordionTrigger} from "./generated/components/accordion";
import {Collapsible, CollapsibleContent, CollapsibleTrigger} from "./generated/components/collapsible";
import {Label} from "./generated/components/label";
import {Select, SelectContent, SelectItem, SelectTrigger, SelectValue} from "./generated/components/select";
import {Tabs, TabsContent, TabsList, TabsTrigger} from "./generated/components/tabs";
import {Toggle} from "./generated/components/toggle";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";

const query = new URLSearchParams(location.search);
const style = query.get("style") ?? "nova";
const mode = query.get("mode") ?? "light";
const appearance = "style-" + style + (mode === "dark" ? " dark" : "");
const vars = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode];
const theme = Object.fromEntries(Object.entries(vars).map(([key, value]) => ["--" + key, value]));
const clicks: Record<string, number> = {};
Object.assign(window, {labelButtonClicks: clicks});

function button(id: string) {
  return {id, onClick: () => { clicks[id] = (clicks[id] ?? 0) + 1; }};
}

function caption(id: string) {
  return <span data-testid={id}>Label for {id}</span>;
}

function label(id: string) {
  return <Label htmlFor={id}>{caption(id)}</Label>;
}

createRoot(document.getElementById("root")!).render(
  <main className={appearance + " flex flex-col gap-2"} style={{...theme,width:540,height:520,padding:24,
    background:"var(--background)",color:"var(--foreground)"}}>
    <div><Label>{caption("toggle")} <Toggle {...button("toggle")}>Inner toggle</Toggle></Label></div>
    <div>{label("toggle-disabled")} <Toggle {...button("toggle-disabled")} disabled>Disabled</Toggle></div>
    <div>{label("toggle-authored")} <Toggle {...button("toggle-authored")} aria-label="Author name">Inner authored</Toggle></div>
    <div>{label("toggle-nonnative")} <Toggle {...button("toggle-nonnative")}
      render={<div/>} nativeButton={false}>Inner nonnative</Toggle></div>
    <div>{label("collapsible")}
      <Collapsible><CollapsibleTrigger {...button("collapsible")}>Inner collapse</CollapsibleTrigger>
        <CollapsibleContent>Open</CollapsibleContent></Collapsible></div>
    <div>{label("accordion")}
      <Accordion><AccordionItem value="item"><AccordionTrigger {...button("accordion")}>Inner accordion</AccordionTrigger>
        <AccordionContent>Open</AccordionContent></AccordionItem></Accordion></div>
    <div>{label("select")}
      <Select><SelectTrigger {...button("select")}><SelectValue placeholder="Inner select"/></SelectTrigger>
        <SelectContent alignItemWithTrigger={false}><SelectItem value="one">One</SelectItem></SelectContent></Select></div>
    <div>{label("tab")}
      <Tabs defaultValue="other"><TabsList><TabsTrigger value="other">Other</TabsTrigger>
        <TabsTrigger {...button("tab")} value="named">Inner tab</TabsTrigger></TabsList>
        <TabsContent value="named">Selected</TabsContent></Tabs></div>
  </main>
);
