import * as React from "react";
import {createRoot} from "react-dom/client";
import {EmptyMedia} from "./generated/components/empty";
import {THEMES} from "../upstream/themes";
import wide from "../tests/fixtures/empty-intrinsic-wide.svg?raw";
import tall from "../tests/fixtures/empty-intrinsic-tall.svg?raw";
import "./generated/reference.css";

const params=new URLSearchParams(location.search),style=params.get("style")||"nova",mode=params.get("mode")||"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));
function asset(xml:string) {
 const svg=new DOMParser().parseFromString(xml,"image/svg+xml").documentElement;
 const root=Object.fromEntries([...svg.attributes].map(a=>[a.name,a.value]));
 const rect=Object.fromEntries([...svg.querySelector("rect")!.attributes].map(a=>[a.name,a.value]));
 return {root,rect};
}
const assets={wide:asset(wide),tall:asset(tall)};
function Asset({kind,id,authored=false}) {
 const data=assets[kind];
 return <svg {...data.root} data-testid={id} style={authored?{width:48,height:18}:undefined}><rect {...data.rect}/></svg>;
}
function Scene() {
 const [phase,setPhase]=React.useState("idle");
 React.useEffect(()=>{window.emptyIntrinsicPhase=setPhase;},[]);
 const variant=phase==="icon"?"icon":"default",swapped=phase==="swap";
 const rows=[
  ["natural","Default media",90,swapped?"tall":"wide",variant,false],
  ["tall","Non-square SVG",210,"tall","default",false],
  ["icon","Icon media",330,"wide","icon",false],
  ["authored","Authored size",450,"wide","default",true]
 ];
 return <main className={"style-"+style+(mode==="dark"?" dark":"")} data-phase={phase}
  style={{...theme,position:"relative",width:600,height:600,background:"var(--background)",color:"var(--foreground)"}}>
  <div style={{position:"absolute",left:24,top:24,fontSize:16,lineHeight:"24px"}}>Empty · intrinsic SVG</div>
  {rows.map(([id,label,top,kind,variant,authored])=><React.Fragment key={id}>
    <div style={{position:"absolute",left:24,top,fontSize:14,lineHeight:"20px"}}>{label}</div>
    <EmptyMedia data-testid={id} variant={variant} style={{position:"absolute",left:350,top}}>
      <Asset kind={kind} id={id+"-svg"} authored={authored}/>
    </EmptyMedia>
  </React.Fragment>)}
 </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
