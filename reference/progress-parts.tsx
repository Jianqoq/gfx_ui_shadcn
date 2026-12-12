import * as React from "react";
import {createRoot} from "react-dom/client";
import {Progress,ProgressLabel,ProgressValue,ProgressTrack,ProgressIndicator} from "./generated/components/progress";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const params=new URLSearchParams(location.search),style=params.get("style")||"nova",mode=params.get("mode")||"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));
const phases=[40,80,null,-0],names=["initial","updated","indeterminate","negative-zero"];
// Keep the last callback arguments separate from the attribute after Base merges props.
const formattedReadings:Record<string,{text:string,raw:string|null}>={};
Object.assign(window,{formattedReadings});
function describe(id:string) {
 return (text:string,value:number|null)=>{
  formattedReadings[id]={text,raw:value===null?null:Object.is(value,-0)?"-0":String(value)};
  return value===null?"Waiting":"Loaded "+text;
 };
}
function Parts({id,label,value,custom=false,children,...props}:any) {
 return <Progress data-testid={id} data-capture={id} value={value} {...props}>
  <ProgressLabel data-capture={id+"-label"}>{label}</ProgressLabel>
  {custom?<ProgressValue data-capture={id+"-value"}>{(text:string)=>text+" loaded"}</ProgressValue>:<ProgressValue data-capture={id+"-value"}/>}
  {children}
 </Progress>;
}
function Demo(){
 const [phase,setPhase]=React.useState(0),value=phases[phase];
 return <main className={"style-"+style+(mode==="dark"?" dark":"")} data-phase={names[phase]}
  style={{...theme,position:"relative",width:840,height:600,background:"var(--background)",color:"var(--foreground)"}}>
  <div style={{position:"absolute",left:24,top:24,fontSize:16,lineHeight:"24px"}}>Progress · native parts</div>
  <button id="advance" onClick={()=>setPhase(p=>(p+1)%4)} style={{position:"absolute",left:644,top:24}}>Advance</button>
  <Parts id="basic" label="Transfer" value={value} style={{position:"absolute",left:24,top:72,width:372}}/>
  <Parts id="extra" label="Empty authored track" value={value} getAriaValueText={describe("extra")} aria-valuetext="Queued" style={{position:"absolute",left:444,top:72,width:372}}>
   <ProgressTrack data-capture="extra-empty"/>
  </Parts>
  <Parts id="custom" label="Objects" value={value} custom style={{position:"absolute",left:24,top:232,width:372}}/>
  <Parts id="nested" label="Outer" value={value} style={{position:"absolute",left:444,top:232,width:372}}>
   <Parts id="inner" label="Inner" value={25} style={{width:"100%"}}/>
  </Parts>
  <Parts id="rtl" label="RTL transfer" dir="rtl" value={value} style={{position:"absolute",left:24,top:392,width:372}}/>
  <Parts id="padded" label="Inherited height" value={value} getAriaValueText={describe("padded")} style={{position:"absolute",left:444,top:392,width:372}}>
   <div data-capture="padded-parent" style={{width:"100%",height:20,padding:3}}>
    <ProgressIndicator data-capture="padded-custom-indicator"/>
   </div>
  </Parts>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Demo/>);
