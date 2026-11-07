import * as React from "react";
import {createRoot} from "react-dom/client";
import {Button} from "./generated/components/button";
import {Label} from "./generated/components/label";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";

const q=new URLSearchParams(location.search),style=q.get("style")??"nova",mode=q.get("mode")??"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function Scene() {
 const [order,setOrder]=React.useState(["First","Second"]),[disabled,setDisabled]=React.useState(false);
 React.useLayoutEffect(()=>{
  (window as any).updateLabelOrder=(op:string)=>{
   if(op==="reordered") setOrder(["Second","First"]);
   else if(op==="inserted") setOrder(["Inserted","Second","First"]);
   else if(op==="removed") setOrder(["Second","First"]);
   else if(op==="restored") setOrder(["First","Second"]);
   else if(op==="disabled") setDisabled(true);
   else throw Error("Unknown order operation "+op);
  };
 },[]);
 return <main className={`style-${style}${mode==="dark"?" dark":""}`} style={{...theme,
  width:480,height:180,padding:24,background:"var(--background)",color:"var(--foreground)"}}>
  <Label data-testid="label"><span data-testid="caption">Choices</span>{order.map(name=>
   <Button key={name} data-testid={name} disabled={name==="First"&&disabled}>{name}</Button>)}</Label>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
