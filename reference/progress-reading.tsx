import * as React from "react";
import {createRoot} from "react-dom/client";
import {Progress,ProgressLabel,ProgressValue} from "./generated/components/progress";
import cases from "../tests/fixtures/progress-reading-cases.json";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const params=new URLSearchParams(location.search),style=params.get("style")||"nova",mode=params.get("mode")||"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));
createRoot(document.getElementById("root")!).render(
 <main className={"style-"+style+(mode==="dark"?" dark":"")} style={{...theme,position:"relative",width:840,height:600,background:"var(--background)",color:"var(--foreground)"}}>
 <div style={{position:"absolute",left:24,top:24,fontSize:16,lineHeight:"24px"}}>Progress · source readings</div>
 {cases.map((item,index)=><section key={item.id} style={{position:"absolute",left:24+420*Math.floor(index/7),top:72+68*(index%7),width:372}}>
   <Progress data-testid={item.id} value={typeof item.value==="string"?Number(item.value):item.value} min={item.min} max={item.max}>
    <ProgressLabel>{item.id}</ProgressLabel><ProgressValue/>
   </Progress>
 </section>)}
 <Progress data-testid="unnamed" value={45} style={{position:"absolute",left:444,top:480,width:372}}/>
 </main>);
