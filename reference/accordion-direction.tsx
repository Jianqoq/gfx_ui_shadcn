import * as React from "react";
import {createRoot} from "react-dom/client";
import {DirectionProvider,useDirection} from "./generated/components/direction";
import {Accordion,AccordionItem,AccordionTrigger,AccordionContent} from "./generated/components/accordion";
import {Button} from "./generated/components/button";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const q=new URLSearchParams(location.search),style=q.get("style")??"nova",mode=q.get("mode")??"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>["--"+k,v]));
function Probe(){const value=useDirection();return <div data-testid="context-probe" style={{height:20}}>Context {value}</div>;}
function Scene(){
 const [context,setContext]=React.useState<"ltr"|"rtl">("rtl");
 const [dir,setDir]=React.useState<undefined|"ltr"|"rtl">(undefined);
 const [orientation,setOrientation]=React.useState<"vertical"|"horizontal">("vertical");
 return <DirectionProvider direction={context}>
  <main className={"style-"+style+(mode==="dark"?" dark":"")} style={{...theme,width:640,height:620,padding:24,display:"flex",flexDirection:"column",gap:16,background:"var(--background)",color:"var(--foreground)",fontSize:14,lineHeight:"20px"}}>
   <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Accordion direction</h2>
   <div data-testid="controls" style={{display:"flex",gap:8,alignItems:"flex-start"}}>
    <Button data-testid="context" onClick={()=>setContext(v=>v==="rtl"?"ltr":"rtl")}>Context</Button>
    <Button data-testid="override" onClick={()=>setDir(v=>v===undefined?"ltr":v==="ltr"?"rtl":undefined)}>Override</Button>
    <Button data-testid="orientation" onClick={()=>setOrientation(v=>v==="vertical"?"horizontal":"vertical")}>Orientation</Button>
   </div>
   <Accordion data-testid="accordion" {...(dir===undefined?{}:{dir})} orientation={orientation} defaultValue={["first"]}>
    {["first","second","disabled"].map((id,i)=><AccordionItem key={id} value={id} disabled={id==="disabled"}>
     <AccordionTrigger data-testid={"trigger-"+id}>{["First heading","Second heading","Disabled heading"][i]}</AccordionTrigger>
     <AccordionContent data-testid={"panel-"+id}>
      <div style={{display:"flex",flexDirection:"column",gap:8}}>
       <div style={{height:20}}>Panel follows inline direction.</div>
       <div data-testid="flow" style={{display:"flex",gap:8,height:24}}>
        <div data-testid="alpha" style={{width:72,height:24,flexShrink:0,background:"var(--muted)"}}/>
        <div data-testid="beta" style={{width:72,height:24,flexShrink:0,background:"var(--accent)"}}/>
       </div>
       <Probe/>
      </div>
     </AccordionContent>
    </AccordionItem>)}
   </Accordion>
   <div data-testid="sibling" style={{height:20}}>Provider alone keeps this layout LTR.</div>
   <div data-testid="status" style={{height:20,color:"var(--muted-foreground)"}}>{context} / {dir??"auto"} / {orientation}</div>
  </main>
 </DirectionProvider>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
