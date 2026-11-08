import * as React from "react";
import {createRoot} from "react-dom/client";
import {Empty,EmptyHeader,EmptyTitle,EmptyDescription,EmptyContent} from "./generated/components/empty";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const params=new URLSearchParams(location.search),style=params.get("style")||"nova",mode=params.get("mode")||"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));
function Scene() {
 const [phase,setPhase]=React.useState("balanced");
 React.useEffect(()=>{window.emptyBalancePhase=setPhase;},[]);
 const leaf={display:"block",width:260,...(phase==="auto"?{textWrapStyle:"auto"}:{})};
 return <main className={"style-"+style+(mode==="dark"?" dark":"")} data-phase={phase}
   style={{...theme,position:"relative",width:600,height:460,background:"var(--background)",color:"var(--foreground)"}}>
   <div style={{position:"absolute",left:24,top:24,fontSize:16,lineHeight:"24px"}}>Empty · balanced text</div>
   <Empty data-testid="empty" style={{position:"absolute",left:100,top:80,width:400,height:320}}>
    <EmptyHeader style={{width:260}}>
     <EmptyTitle>No tasks</EmptyTitle>
     <EmptyDescription style={{width:260}}><span data-testid="message" style={leaf}>No tasks to show right now. Add a task to get started.</span></EmptyDescription>
    </EmptyHeader>
    <EmptyContent style={{width:260}}><span data-testid="detail" style={leaf}>Your files will appear here when you upload a document.</span></EmptyContent>
   </Empty>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
