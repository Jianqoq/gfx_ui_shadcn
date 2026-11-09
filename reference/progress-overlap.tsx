import * as React from "react";
import {createRoot} from "react-dom/client";
import {flushSync} from "react-dom";
import {Progress,ProgressLabel,ProgressValue} from "./generated/components/progress";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const params=new URLSearchParams(location.search),style=params.get("style")||"nova",mode=params.get("mode")||"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));
const layers=[0,1,0,1];
function Demo(){
 const [phase,setPhase]=React.useState(0);
 (window as any).advanceOverlap=()=>flushSync(()=>setPhase(index=>(index+1)%4));
 (window as any).overlapPhase=phase;
 return <main className={"style-"+style+(mode==="dark"?" dark":"")}
  style={{...theme,position:"relative",width:360,height:80,background:"var(--background)",color:"var(--foreground)"}}>
  <style>{`
   [data-capture] > [data-slot=progress-track]{position:absolute;left:0;top:0;height:40px;background:#16a34a;border-radius:0}
   [data-capture] > [data-slot=progress-track] > [data-slot=progress-indicator]{background:#f59e0b;border-radius:0;transition:none}
  `}</style>
  <Progress data-capture="overlap" value={50} style={{position:"absolute",left:20,top:20,width:300,height:40,gap:0}}>
   <ProgressLabel style={{position:"absolute",left:0,top:0,width:300,height:40,background:"#2563eb",zIndex:layers[phase]}}>
    <span style={{display:"none"}}>Overlay</span>
   </ProgressLabel>
   <ProgressValue style={{display:"none"}}/>
  </Progress>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Demo/>);
