import * as React from "react";
import {Accordion,AccordionItem,AccordionTrigger,AccordionContent} from "./generated/components/accordion";
import {Button} from "./generated/components/button";
function Body({mode}) {
  const [active,setActive]=React.useState(true);
  const [status,setStatus]=React.useState("Ready");const count=React.useRef(0);
  const navigate=(event)=>{
    if (event.defaultPrevented) return;
    event.preventDefault();
    count.current++;
    setStatus(`${event.currentTarget.getAttribute("href")} · ${count.current}`);
  };
  return <div style={{display:"flex",flexDirection:"column",alignItems:"flex-start",gap:12,color:"var(--muted-foreground)"}}>
    <a data-testid={`${mode}-doc`} href={active?"#docs":undefined} onClick={active?navigate:undefined}>Read documentation</a>
    <a data-testid={`${mode}-placeholder`}>Placeholder anchor</a>
    <a data-testid={`${mode}-next`} href="../next" onClick={navigate}>Next destination</a>
    <a data-testid={`${mode}-glyphs`} href="#glyphs" onClick={navigate}>Typography &amp; glyphs</a>
    <Button data-testid={`${mode}-toggle`} onClick={()=>setActive(v=>!v)}>Toggle destination</Button>
    <output data-testid={`${mode}-status`} style={{fontSize:12,lineHeight:"20px"}}>{status}</output>
  </div>;
}
function Panel({mode,style,theme}) {
  const [value,setValue]=React.useState(["links"]);
  return <section className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",minHeight:640,padding:24,background:"var(--background)",color:"var(--foreground)",display:"flex",flexDirection:"column",gap:16}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Native text links</h2>
    <Accordion value={value} onValueChange={setValue}>
      <AccordionItem value="links"><AccordionTrigger data-testid={`${mode}-trigger`}>Inherited link styles</AccordionTrigger>
      <AccordionContent><Body mode={mode}/></AccordionContent></AccordionItem>
    </Accordion>
  </section>;
}
export function ProseLinks({style,theme}) {
  return <div style={{display:"flex",width:920,minHeight:640}}>{["light","dark"].map(mode=><Panel key={mode} mode={mode} style={style} theme={theme}/>)}</div>;
}
