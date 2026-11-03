import * as React from "react";
import {ItemDescription} from "./generated/components/item";
import cases from "../tests/fixtures/inline-description-cases.json";
export function InlineDescriptions({style,theme}) {
 const query=new URLSearchParams(location.search),mode=query.get("mode")??"light";
 const spec=cases.find(c=>c.name===query.get("case"))??cases[0];
 const [count,setCount]=React.useState(0);
 let linkIndex=0;
 return <main className={"style-"+style+(mode==="dark"?" dark":"")}
  style={{...theme(mode),width:760,height:540,padding:24,background:"var(--background)",color:"var(--foreground)"}}>
  <ItemDescription data-testid="description" dir={spec.direction} style={{width:spec.width,height:spec.height,whiteSpace:spec.whiteSpace}}>
   {spec.runs.map((run,index)=>{
    if(run.break)return <br key={index}/>;
    if(run.link){
     const anchor=<a data-testid={"link-"+linkIndex++} href={run.link} onClick={event=>{event.preventDefault();setCount(v=>v+1);}}>{run.text}</a>;
     return run.nested?<span key={index}>{anchor}</span>:React.cloneElement(anchor,{key:index});
    }
    return <span key={index} style={{fontSize:run.size,fontWeight:run.weight,color:run.color}}>{run.text}</span>;
   })}
  </ItemDescription>
  <output data-testid="count" style={{display:"none"}}>{count}</output>
 </main>;
}
