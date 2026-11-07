import * as React from "react";
import {createRoot} from "react-dom/client";
import {Label} from "./generated/components/label";
import {FieldLabel} from "./generated/components/field";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";

const query=new URLSearchParams(location.search);
const style=query.get("style")??"nova",mode=query.get("mode")??"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function Scene() {
  const [recolored,recolor]=React.useState(false),[late,append]=React.useState(false),[roomy,resize]=React.useState(false);
  React.useLayoutEffect(()=>{
    (window as any).applyLabelTypography=(op:string)=>{
      if(op==="recolor") recolor(true);else if(op==="append") append(true);else if(op==="resize") resize(true);
      else throw Error("Unknown typography operation "+op);
    };
  },[]);
  return <main className={`style-${style}${mode==="dark"?" dark":""}`} style={{...theme,
    width:440,height:250,padding:24,display:"flex",flexDirection:"column",gap:16,
    background:"var(--background)",fontFamily:"Inter",fontSize:32,lineHeight:"40px",fontWeight:400,
    color:recolored?(mode==="dark"?"rgb(94,234,212)":"rgb(190,24,93)"):"var(--foreground)"}}>
    <Label data-testid="scalar"><span data-testid="scalar-text">Scalar label</span></Label>
    <Label data-testid="custom"><span data-testid="custom-a">Plain text</span><span data-testid="custom-b">Details</span>
      {late&&<span data-testid="late">Late child</span>}</Label>
    <FieldLabel data-testid="field" style={{width:"100%"}}><span data-testid="field-a">Field label</span><span data-testid="field-b">Value</span></FieldLabel>
    <Label data-testid="alternate" style={{fontSize:roomy?20:18,lineHeight:roomy?"28px":"26px",fontWeight:roomy?700:600}}>
      <span data-testid="alternate-text">Root override</span></Label>
  </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
