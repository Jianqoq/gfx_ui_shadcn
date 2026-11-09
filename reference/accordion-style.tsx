import * as React from "react";
import {createRoot} from "react-dom/client";
import {Accordion,AccordionItem,AccordionTrigger,AccordionContent} from "./generated/components/accordion";
import {Button} from "./generated/components/button";
import {Input} from "./generated/components/input";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const q=new URLSearchParams(location.search),initial=q.get("style")??"nova",mode=q.get("mode")??"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>["--"+k,v]));
function Scene(){
 const [skin,setSkin]=React.useState(initial),[roomy,setRoomy]=React.useState(false),[keep,setKeep]=React.useState(false);
 return <main className={"style-"+skin+(mode==="dark"?" dark":"")} style={{...theme,width:760,height:580,padding:24,display:"flex",flexDirection:"column",gap:16,fontSize:14,lineHeight:"20px",color:"var(--foreground)",background:"var(--background)"}}>
  <style>{".custom-inner{padding:6px var(--inner-pad) 4px;background:var(--muted);border-radius:4px}"}</style>
  <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Accordion part styles</h2>
  <div data-testid="controls" style={{display:"flex",gap:8}}>
   <Button data-testid="padding" onClick={()=>setRoomy(v=>!v)}>Padding</Button>
   <Button data-testid="skin" onClick={()=>setSkin(v=>v==="nova"?"vega":"nova")}>Style</Button>
   <Button data-testid="keep" onClick={()=>setKeep(v=>!v)}>Keep body</Button>
  </div>
  <Accordion data-testid="accordion" defaultValue={["entry"]} keepMounted={keep} style={{width:500,gap:8}}>
   <AccordionItem data-testid="item" value="entry" style={{paddingLeft:12,paddingRight:12}}>
    <AccordionTrigger data-testid="trigger" className={skin==="nova"?"py-2.5 rounded-lg":"py-4 rounded-md"} style={{paddingLeft:10,paddingRight:10}}>Custom content container</AccordionTrigger>
    <AccordionContent data-testid="panel" className="custom-inner" style={{width:400,"--inner-pad":roomy?"28px":"12px"} as React.CSSProperties}>
     <div data-testid="body" style={{display:"flex",flexDirection:"column",gap:8}}>
      <div data-testid="caption" style={{height:20}}>Inner styles remain independent.</div>
      <Input data-testid="editor" defaultValue="Fresh value"/>
     </div>
    </AccordionContent>
   </AccordionItem>
  </Accordion>
  <div data-testid="status" style={{height:20,color:"var(--muted-foreground)"}}>{roomy?"Roomy":"Compact"} · {skin==="nova"?"Nova":"Vega"} · Keep {keep?"on":"off"}</div>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
