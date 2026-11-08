import * as React from "react";
import {createRoot} from "react-dom/client";
import {Progress,ProgressLabel,ProgressValue} from "./generated/components/progress";
import cases from "../tests/fixtures/progress-domain-cases.json";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const params=new URLSearchParams(location.search),style=params.get("style")||"nova",mode=params.get("mode")||"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));
const number=(value:any)=>value===null?null:Number(value);
(window as any).__domainInputs=cases;
createRoot(document.getElementById("root")!).render(
 <main className={"style-"+style+(mode==="dark"?" dark":"")} style={{...theme,position:"relative",width:840,height:660,background:"var(--background)",color:"var(--foreground)"}}>
  <div style={{position:"absolute",left:24,top:24,fontSize:16,lineHeight:"24px"}}>Progress · source domains</div>
  {cases.map((item,index)=><Progress key={item.id} data-testid={item.id}
    value={number(item.value)} min={number(item.min)!} max={number(item.max)!}
    style={{position:"absolute",left:24+420*Math.floor(index/8),top:72+68*(index%8),width:372}}>
   <ProgressLabel>{item.id}</ProgressLabel><ProgressValue/>
  </Progress>)}
 </main>);
