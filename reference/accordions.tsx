import * as React from "react";
import {Accordion, AccordionItem, AccordionTrigger, AccordionContent} from "./generated/components/accordion";
import {Button} from "./generated/components/button";
import {Input} from "./generated/components/input";
export function Accordions({style, theme}) {
  return <div style={{display:"flex",width:920,minHeight:640}}>{["light","dark"].map(mode =>
    <AccordionPanel key={mode} mode={mode} style={style} theme={theme}/>)}</div>;
}
function AccordionPanel({mode, style, theme}) {
  const showContent=new URLSearchParams(location.search).get("parts")!=="triggers";
  const [value,setValue] = React.useState(["first"]);
  const [disabled,setDisabled] = React.useState(false);
  const [keep,setKeep] = React.useState(false);
  const [veto,setVeto] = React.useState(false);
  const [events,setEvents] = React.useState<string[]>([]);
  const trace=(event:string)=>setEvents(previous=>[...previous,event]);
  return <section className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",padding:24,background:"var(--background)",color:"var(--foreground)",display:"flex",flexDirection:"column",gap:16}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Accordion</h2>
    <Accordion value={value} disabled={disabled} keepMounted={keep} data-testid={`${mode}-accordion`} onValueChange={(next,details)=>{
      trace(`root:${next.join(",")}`); if(veto){details.cancel();return;} setValue(next);
    }}>
      {[["first","Is it accessible?","Yes. It follows the WAI-ARIA design pattern."],
        ["second","Can I customize it?","Yes. Compose native content inside each item."],
        ["disabled","Disabled item","This panel is disabled."]].map(([id,label,body]) =>
        <AccordionItem key={id} value={id} disabled={id==="disabled"} onOpenChange={open=>trace(`item:${id}:${open}`)} data-testid={`${mode}-item-${id}`}>
          <AccordionTrigger data-testid={`${mode}-trigger-${id}`}>{label}</AccordionTrigger>
          {showContent?<AccordionContent data-testid={`${mode}-content-${id}`}><p data-testid={`${mode}-paragraph-${id}`}>{body}</p>{id==="second"?<Input data-testid={`${mode}-body-input`} aria-label="Body state" defaultValue="Fresh body"/>:null}</AccordionContent>:null}
        </AccordionItem>)}
    </Accordion>
    <div style={{display:"flex",flexWrap:"wrap",gap:8}}>
      <Button data-testid={`${mode}-disable`} onClick={()=>setDisabled(v=>!v)}>Toggle disabled</Button>
      <Button data-testid={`${mode}-open-second`} onClick={()=>setValue(["second"])}>Open second</Button>
      <Button data-testid={`${mode}-veto`} onClick={()=>setVeto(v=>!v)}>Toggle veto</Button>
      <Button data-testid={`${mode}-keep`} onClick={()=>setKeep(v=>!v)}>Toggle retention</Button>
    </div>
    <div data-testid={`${mode}-events`} style={{fontSize:12,lineHeight:"20px",color:"var(--muted-foreground)",overflowWrap:"anywhere"}}>{events.join(" | ")||"Ready"}</div>
  </section>;
}
