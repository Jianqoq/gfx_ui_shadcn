import * as React from "react";
import {createPortal} from "react-dom";
import {createRoot} from "react-dom/client";
import {Button} from "./generated/components/button";
import {Label} from "./generated/components/label";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";

const query=new URLSearchParams(location.search);
const style=query.get("style")??"nova", mode=query.get("mode")??"light";
const appearance=`style-${style}${mode==='dark'?' dark':''}`;
const vars=THEMES.find(theme=>theme.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));

function Scene() {
 const [phase,setPhase]=React.useState("implicit");
 React.useLayoutEffect(()=>{(window as any).setLabelPortalPhase=setPhase;},[]);
 const target=["implicit","direct","implicit_again"].includes(phase)?undefined:
  phase==="generic"?"generic":"remote";
 const click=(name:string)=>{((window as any).labelPortalClicks??=[]).push(name);};
 return <main className={appearance+" flex flex-col"} style={{...theme,width:480,height:180,padding:24,
  background:"var(--background)",color:"var(--foreground)"}}>
  <Label data-testid="label" htmlFor={target}>
   <span data-testid="caption">Choices</span>
   {phase!=="detached"&&createPortal(
    <div className={appearance} style={{...theme,position:"absolute",left:24,top:88}}>
     <Button id="remote" data-testid="Remote" disabled={phase==="disabled"}
      style={{display:phase==="hidden"?"none":undefined}} onClick={()=>click("Remote")}>Remote</Button>
    </div>,document.body)}
   <Button data-testid="Local" onClick={()=>click("Local")}>Local</Button>
   <Button render={<div id="generic" />} nativeButton={false} data-testid="Generic"
    style={{position:"absolute",left:180,top:88}} onClick={()=>click("Generic")}>Generic</Button>
  </Label>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
