import * as React from "react";
import {createRoot} from "react-dom/client";
import {flushSync} from "react-dom";
import {Progress,ProgressLabel,ProgressValue} from "./generated/components/progress";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const params=new URLSearchParams(location.search),style=params.get("style")||"nova",mode=params.get("mode")||"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));
function Demo(){
 const [advanced,setAdvanced]=React.useState(false);
 (window as any).advanceProgress=()=>flushSync(()=>setAdvanced(true));
 return <main className={"style-"+style+(mode==="dark"?" dark":"")}
  style={{...theme,position:"relative",width:840,height:300,background:"var(--background)",color:"var(--foreground)"}}>
  <style>{`
   :is(.authored,.modern)>[data-slot=progress-track]{height:32px}
   :is(.authored,.modern) [data-slot=progress-indicator]{height:20px!important;width:var(--width)!important;
    background-color:var(--paint)!important;border-radius:var(--corner);opacity:var(--opacity);
    border:var(--border) solid rgb(90 90 90)}
  `}</style>
  <div style={{position:"absolute",left:24,top:24,fontSize:16,lineHeight:"24px"}}>Progress · native style transitions</div>
  {["default","authored","modern"].map((kind,index)=><Progress key={kind} className={kind} data-capture={kind} value={advanced?80:40}
   style={{position:"absolute",left:24+420*(index%2),top:index<2?92:196,width:372,
    "--width":advanced?"180px":"72px","--paint":kind==="modern"?(advanced?"color(srgb 0 0 1)":"color(srgb 1 0 0)"):(advanced?"rgb(0 0 255)":"rgb(255 0 0)"),
    "--corner":advanced?"8px":"4px","--opacity":advanced?0.6:1,"--border":advanced?"6px":"2px"} as React.CSSProperties}>
   <ProgressLabel>{kind==="default"?"Controlled value":kind==="authored"?"Consumer-owned styles":"Modern color syntax"}</ProgressLabel><ProgressValue/>
  </Progress>)}
 </main>;
}
createRoot(document.getElementById("root")!).render(<Demo/>);
