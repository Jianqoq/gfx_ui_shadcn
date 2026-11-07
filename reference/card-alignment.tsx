import * as React from "react";
import {createRoot} from "react-dom/client";
import {Card,CardHeader,CardTitle,CardDescription,CardContent,CardFooter} from "./generated/components/card";
import {Button} from "./generated/components/button";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const q=new URLSearchParams(location.search),style=q.get("style")??"nova",mode=q.get("mode")??"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function Scene() {
 const [align,setAlign]=React.useState<React.CSSProperties["textAlign"]>("center");
 const [dir,setDir]=React.useState("rtl");
 return <main className={`style-${style}${mode==="dark"?" dark":""} flex flex-col gap-4`}
  style={{...theme,width:480,height:380,padding:24,background:"var(--background)",color:"var(--foreground)"}}>
  <div className="flex gap-2">{[["center","Center"],["left","Left"],["right","Right"],["clear","Default"],["ltr","LTR"]].map(([id,label])=>
   <Button key={id} data-testid={id} variant="outline" size="sm" onClick={()=>{
    if(id==="ltr")setDir("ltr");else setAlign(id==="clear"?undefined:id as React.CSSProperties["textAlign"]);
   }}>{label}</Button>)}</div>
  <div dir={dir} style={{textAlign:align,width:"100%"}}>
   <Card data-testid="card">
    <CardHeader data-testid="header">
     <CardTitle data-testid="title"><div data-text="title" style={{width:"100%"}}>Custom alignment</div></CardTitle>
     <CardDescription data-testid="description"><div data-text="description" style={{width:"100%"}}>Native Card composition</div></CardDescription>
    </CardHeader>
    <CardContent data-testid="content"><div data-text="content" style={{width:"100%"}}>Content follows parent</div></CardContent>
    <CardFooter data-testid="footer"><div data-text="footer" style={{width:"100%"}}>Footer follows parent</div></CardFooter>
   </Card>
  </div>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
