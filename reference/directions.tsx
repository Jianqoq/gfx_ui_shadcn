import * as React from "react";
import {createPortal} from "react-dom";
import {DirectionProvider,useDirection} from "./generated/components/direction";
import {Button} from "./generated/components/button";
import {ToggleGroup,ToggleGroupItem} from "./generated/components/toggle-group";
import {RadioGroup,RadioGroupItem} from "./generated/components/radio-group";
function Probe({id,label}) {
 const direction=useDirection();
 return <div data-testid={id} style={{display:"flex",gap:12,height:20}}><span>{label}</span><span>{direction}</span></div>;
}
function Scope({direction,fragment,children}) {
 const section=content=><section data-testid="scope" style={{display:"flex",flexDirection:"column",gap:12}}>{content}</section>;
 return fragment?section(<DirectionProvider direction={direction}>{children}</DirectionProvider>):
  <DirectionProvider direction={direction}>{section(children)}</DirectionProvider>;
}
export function Directions({style,theme}) {
 const fragment=new URLSearchParams(location.search).get("fragment")==="1";
 const [direction,setDirection]=React.useState<"ltr"|"rtl">("rtl");
 const [radio,setRadio]=React.useState("b");
 const mode=new URLSearchParams(location.search).get("mode")==="dark"?"dark":"light";
 return <main className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:640,height:620,padding:24,display:"flex",flexDirection:"column",gap:16,background:"var(--background)",color:"var(--foreground)"}}>
  <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Direction context</h2>
  <Button data-testid="toggle" style={{alignSelf:"flex-start"}} onClick={()=>setDirection(d=>d==="rtl"?"ltr":"rtl")}>Toggle direction</Button>
  <Probe id="outside" label="Outside provider"/>
  <Scope direction={direction} fragment={fragment}>
    <Probe id="inherited" label="Inherited"/>
    <DirectionProvider><Probe id="nested" label="Nested default"/></DirectionProvider>
    <ToggleGroup data-testid="toggles" aria-label="Context toggles" variant="outline" spacing={0} defaultValue={["b"]}>
     {["a","b","c"].map(v=><ToggleGroupItem data-testid={`toggle-${v}`} key={v} value={v}>{v.toUpperCase()}</ToggleGroupItem>)}
    </ToggleGroup>
    <RadioGroup data-testid="radios" aria-label="Context radios" value={radio} onValueChange={setRadio}>
     {["a","b","c"].map(v=><label key={v} style={{display:"flex",alignItems:"center",gap:8,height:20}}><RadioGroupItem data-testid={`radio-${v}`} value={v} aria-label={`Radio ${v.toUpperCase()}`}/><span>{v.toUpperCase()}</span></label>)}
    </RadioGroup>
    {createPortal(<div style={{...theme(mode),position:"absolute",left:24,top:552,width:592,color:"var(--foreground)"}}><Probe id="portal" label="Portal"/></div>,document.body)}
  </Scope>
  <DirectionProvider direction="rtl"><Probe id="sibling" label="Sibling provider"/></DirectionProvider>
  <p style={{color:"var(--muted-foreground)"}}>Context affects interaction; layout stays LTR.</p>
 </main>;
}
