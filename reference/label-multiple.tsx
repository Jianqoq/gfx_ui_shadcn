import * as React from "react";
import {createRoot} from "react-dom/client";
import {Label} from "./generated/components/label";
import {Input} from "./generated/components/input";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const q=new URLSearchParams(location.search),style=q.get("style")??"nova",mode=q.get("mode")??"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function Scene() {
 return <main className={`style-${style}${mode==="dark"?" dark":""} flex flex-col gap-2`}
  style={{...theme,width:480,height:220,padding:24,background:"var(--background)",color:"var(--foreground)"}}>
  <Label data-testid="first" htmlFor="input">Account name</Label>
  <Label data-testid="second" htmlFor="input">Legal name</Label>
  <Input data-testid="input" id="input" placeholder="Name"/>
  <Label htmlFor="other">
   <span>Billing</span><span>name</span>
  </Label>
  <Input data-testid="other" id="other" placeholder="Other input"/>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
