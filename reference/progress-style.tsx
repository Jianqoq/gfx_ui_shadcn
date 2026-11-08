import * as React from "react";
import {createRoot} from "react-dom/client";
import {Progress,ProgressLabel,ProgressValue} from "./generated/components/progress";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const params=new URLSearchParams(location.search),style=params.get("style")||"nova",mode=params.get("mode")||"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));
const phases=["zero","width","token"];
function Demo(){
 const [phase,setPhase]=React.useState(0);
 return <main className={"style-"+style+(mode==="dark"?" dark":"")} data-phase={phases[phase]}
  style={{...theme,"--border":phase===2?"rgb(40 150 100)":"rgb(80 110 140)","--consumer-width":phase===0?"0px":"2px",
   display:"flex",flexDirection:"column",padding:24,gap:24,width:688,height:328,background:"var(--background)",color:"var(--foreground)"} as React.CSSProperties}>
  <style>{`
   .case{width:640px;height:92px;padding:12px}
   .case>[data-slot=progress-label]{width:180px;height:24px}
   .case>[data-slot=progress-value]{width:80px;height:24px}
   .case>[data-slot=progress-track]{height:24px}
   .case [data-slot=progress-indicator]{height:16px!important}
   .case,.case [data-slot]{border-width:var(--consumer-width)}
   .case.custom,.case.custom [data-slot]{border-color:rgb(190 90 40)}
  `}</style>
  <div style={{fontSize:16,lineHeight:"24px"}}>Progress · consumer borders</div>
  {["theme","custom"].map(group=><Progress key={group} className={"case "+group} data-group={group} data-capture={group+"-root"} value={75}>
   <ProgressLabel data-capture={group+"-label"}>{group==="custom"?"Caller color":"Theme border"}</ProgressLabel>
   <ProgressValue data-capture={group+"-value"}/>
  </Progress>)}
  <button id="advance" onClick={()=>setPhase(p=>p+1)} style={{display:"none"}}>Next</button>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Demo/>);
