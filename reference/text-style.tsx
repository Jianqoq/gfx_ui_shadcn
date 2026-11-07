import * as React from "react";
import {createRoot} from "react-dom/client";
import {Card,CardHeader,CardTitle,CardDescription,CardContent} from "./generated/components/card";
import {Label} from "./generated/components/label";
import {Button} from "./generated/components/button";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const q=new URLSearchParams(location.search),style=q.get("style")??"nova",initial=q.get("mode")??"light";
function Scene() {
 const [custom,setCustom]=React.useState(false),[mode,setMode]=React.useState(initial),[step,setStep]=React.useState(0);
 const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
 const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
 const fontSize=step===1||step===5?18:step===2||step===3?24:undefined;
 const childSize=step===3?28:undefined;
 const authored:React.CSSProperties={...(custom?{fontFamily:"serif",fontWeight:700,color:"rgb(20, 60, 180)"}:{}),fontSize};
 return <main className={`style-${style}${mode==="dark"?" dark":""} flex flex-col gap-4`}
  style={{...theme,width:480,height:300,padding:24,background:"var(--background)",color:"var(--foreground)"}}>
  <div className="flex gap-2">
   <Button data-testid="apply" variant="outline" size="sm" onClick={()=>setCustom(true)}>Customize</Button>
   <Button data-testid="reset" variant="outline" size="sm" onClick={()=>setCustom(false)}>Reset</Button>
   <Button data-testid="palette" variant="outline" size="sm" onClick={()=>setMode(mode==="dark"?"light":"dark")}>Theme</Button>
   <Button data-testid="size" variant="outline" size="sm" onClick={()=>setStep((step+1)%7)}>Size</Button>
  </div>
  <Card data-testid="card" size={step===4||step===5?"sm":"default"}><CardHeader data-testid="header">
   <CardTitle data-testid="title" style={authored}><div data-text="title" style={{width:"100%",fontSize:childSize}}>Account settings</div></CardTitle>
   <CardDescription data-testid="description"><div style={{width:"100%"}}>Only the supplied properties change.</div></CardDescription>
  </CardHeader><CardContent data-testid="content">
   <Label data-testid="label" style={{...authored,width:"100%"}}><span data-text="label" style={{width:"100%",fontSize:childSize}}>Notifications</span></Label>
  </CardContent></Card>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
