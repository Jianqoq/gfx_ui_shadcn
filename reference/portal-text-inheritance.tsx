import * as React from "react";
import {createRoot} from "react-dom/client";
import {createPortal} from "react-dom";
import {Card,CardContent,CardFooter} from "./generated/components/card";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const q=new URLSearchParams(location.search),skin=q.get("style")??"nova",mode=q.get("mode")??"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
Object.entries(vars).forEach(([k,v])=>document.body.style.setProperty("--"+k,String(v)));
document.body.className="style-"+skin+(mode==="dark"?" dark":"");
Object.assign(document.body.style,{background:"var(--background)",color:"var(--foreground)",fontFamily:"Inter",fontSize:"14px",lineHeight:"20px",margin:"0"});
const phases=["default","logical","body","local","hidden","reset"];
function Scene(){
 const [phase,setPhase]=React.useState(0);
 const custom=phase>0&&phase<5,body=phase>=2&&phase<5;
 React.useLayoutEffect(()=>{Object.assign(document.body.style,{
  fontFamily:"Inter",fontSize:body?"18px":"14px",lineHeight:body?"26px":"20px",
  fontWeight:body?"500":"400",color:body?"rgb(100, 40, 150)":"var(--foreground)",textAlign:body?"center":"left"
 })},[body]);
 return <main style={{width:900,height:600,padding:24}}>
  <Card data-testid="logical-owner" style={{width:320,...(custom?{fontSize:24,fontFamily:"Georgia",fontWeight:700,color:"rgb(180, 20, 40)",textAlign:"right"}:{}),...(phase===4?{display:"none"}:{})}}>
   <CardContent>Logical Card</CardContent>
   {createPortal(<div data-testid="physical-root" style={{position:"absolute",left:450,top:72,width:360}}>
    <CardFooter data-testid="floating-footer" style={phase===3?{fontSize:22,fontFamily:"Consolas",fontWeight:600,color:"rgb(20, 130, 70)",textAlign:"left"}:{}}>
     <span data-testid="floating-text">Floating footer</span>
    </CardFooter>
   </div>,document.body)}
  </Card>
  <div style={{position:"absolute",left:24,top:350,display:"flex",gap:16}}>
   {phases.map((p,i)=><button key={p} data-testid={p} onClick={()=>setPhase(i)}>{p}</button>)}
  </div>
 </main>
}
createRoot(document.getElementById("root")!).render(<Scene/>);
