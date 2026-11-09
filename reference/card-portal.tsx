import * as React from "react";
import {createRoot} from "react-dom/client";
import {createPortal} from "react-dom";
import {Card,CardHeader,CardTitle,CardDescription,CardAction,CardContent,CardFooter} from "./generated/components/card";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const q=new URLSearchParams(location.search),skin=q.get("style")??"nova",mode=q.get("mode")??"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
Object.entries(vars).forEach(([k,v])=>document.body.style.setProperty("--"+k,String(v)));
document.body.className="style-"+skin+(mode==="dark"?" dark":"");
Object.assign(document.body.style,{background:"var(--background)",color:"var(--foreground)",fontFamily:"Inter",fontSize:"14px",lineHeight:"20px",margin:"0"});
function Scene(){
 const [small,setSmall]=React.useState(false),[space,setSpace]=React.useState<number|undefined>();
 return <main style={{width:900,height:600,padding:24}}>
  <Card data-testid="card" size={small?"sm":"default"} style={{width:320,...(space===undefined?{}:{"--card-spacing":space+"px"})} as React.CSSProperties}>
   <CardHeader data-testid="header"><CardTitle data-testid="title">Source card</CardTitle>
    {createPortal(<div data-testid="portal" style={{position:"absolute",left:450,top:72,width:360,display:"flex",flexDirection:"column",gap:8}}>
     <CardTitle data-testid="floating-title">Floating title</CardTitle>
     <CardDescription data-testid="floating-description">Outside the source Card</CardDescription>
     <CardAction data-testid="floating-action"><span>Floating action</span></CardAction>
     <CardFooter data-testid="floating-footer"><span>Floating footer</span></CardFooter>
     <Card data-testid="inner-card"><CardHeader data-testid="inner-header"><CardTitle data-testid="inner-title">Nested card</CardTitle></CardHeader>
      <CardContent>Independent content</CardContent><CardFooter data-testid="inner-footer">Independent footer</CardFooter></Card>
    </div>,document.body)}
   </CardHeader>
   <CardContent data-testid="content">Source content</CardContent>
  </Card>
  <div style={{position:"absolute",left:24,top:350,display:"flex",gap:16}}>
   <button data-testid="default" onClick={()=>{setSmall(false);setSpace(undefined)}}>Default</button>
   <button data-testid="small" onClick={()=>{setSmall(true);setSpace(undefined)}}>Small</button>
   <button data-testid="spacing" onClick={()=>setSpace(32)}>Spacing 32</button>
  </div>
 </main>
}
createRoot(document.getElementById("root")!).render(<Scene/>);
