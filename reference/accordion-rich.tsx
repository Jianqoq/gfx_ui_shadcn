import * as React from "react";
import {createRoot} from "react-dom/client";
import {Accordion,AccordionItem,AccordionTrigger,AccordionContent} from "./generated/components/accordion";
import {Button} from "./generated/components/button";
import {Input} from "./generated/components/input";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const q=new URLSearchParams(location.search),style=q.get("style")??"nova",mode=q.get("mode")??"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>["--"+k,v]));
function Scene(){
 const [keep,setKeep]=React.useState(false),[count,setCount]=React.useState(0);
 const route=(e:React.MouseEvent)=>{e.preventDefault();setCount(n=>n+1);};
 return <main className={"style-"+style+(mode==="dark"?" dark":"")} style={{...theme,width:760,height:650,padding:24,display:"flex",flexDirection:"column",gap:16,background:"var(--background)",color:"var(--foreground)",fontSize:14,lineHeight:"20px"}}>
  <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Accordion rich content</h2>
  <Button data-testid="keep" style={{alignSelf:"flex-start"}} onClick={()=>setKeep(v=>!v)}>Keep body</Button>
  <Accordion data-testid="accordion" defaultValue={["details"]} keepMounted={keep}>
   <AccordionItem value="details">
    <AccordionTrigger data-testid="trigger">
     <span style={{flexGrow:1,flexBasis:0,minWidth:0}}><strong>Replay</strong>{" settings · editable"}</span>
    </AccordionTrigger>
    <AccordionContent data-testid="panel">
     <div data-testid="body" style={{width:420,maxWidth:"100%"}}>
      <p data-testid="paragraph-first" style={{color:"var(--muted-foreground)"}}>Read <a data-testid="guide" href="#guide" onClick={route}>the replay guide and complete execution notes covering orders, fills and fees</a>{" before placing an order. "}<strong>Fills remain visible.</strong></p>
      <p data-testid="paragraph-second" style={{color:"var(--muted-foreground)"}}>Open <a data-testid="orders" href="#orders" onClick={route}>order history</a>{" or read "}<a data-testid="placeholder">the placeholder</a>{" without leaving this page."}</p>
      <Input data-testid="editor" defaultValue="Fresh value" style={{width:260}}/>
     </div>
    </AccordionContent>
   </AccordionItem>
   <AccordionItem value="other">
    <AccordionTrigger data-testid="trigger-other">Another section</AccordionTrigger>
    <AccordionContent><p>Second body.</p></AccordionContent>
   </AccordionItem>
   <AccordionItem value="disabled" disabled>
    <AccordionTrigger data-testid="trigger-disabled">Disabled section</AccordionTrigger>
   </AccordionItem>
  </Accordion>
  <div data-testid="status" style={{height:20,color:"var(--muted-foreground)"}}>{"Retention "+(keep?"on":"off")+" · "+count+" navigations"}</div>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
