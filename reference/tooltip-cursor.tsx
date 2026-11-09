import * as React from "react";
import {createRoot} from "react-dom/client";
import {Tooltip,TooltipProvider,TooltipTrigger,TooltipContent} from "./generated/components/tooltip";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const q=new URLSearchParams(location.search),skin=q.get("style")??"nova",mode=q.get("mode")??"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>["--"+k,v]));
type Axis="none"|"x"|"y"|"both";
function Scene(){
 // Tooltip portals are body children, outside this fixture's main element.
 React.useLayoutEffect(()=>{
  Object.entries(theme).forEach(([key,value])=>document.body.style.setProperty(key,String(value)));
  document.body.className="style-"+skin+(mode==="dark"?" dark":"");
  document.body.style.background="var(--background)";
 },[]);
 const [axis,setAxis]=React.useState<Axis>((q.get("axis")??"none") as Axis),[shift,setShift]=React.useState(false);
 React.useLayoutEffect(()=>{(window as any).trackingControls={setAxis,setShift};},[]);
 return <main className={"style-"+skin+(mode==="dark"?" dark":"")} style={{...theme,width:760,height:580,color:"var(--foreground)",background:"var(--background)",fontSize:14,lineHeight:"20px"}}>
  <TooltipProvider delay={0} closeDelay={250}>
   <Tooltip trackCursorAxis={axis}>
    <TooltipTrigger data-testid="trigger" style={{position:"absolute",left:shift?180:140,top:shift?210:180,width:220,height:70,background:"var(--secondary)",borderRadius:8}}>Cursor target</TooltipTrigger>
    <TooltipContent data-testid="popup"><span data-testid="caption">Retained cursor content</span></TooltipContent>
   </Tooltip>
  </TooltipProvider>
  <button data-testid="outside" style={{position:"absolute",left:24,top:420}}>Outside</button>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
