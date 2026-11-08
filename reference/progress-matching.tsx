import * as React from "react";
import {createRoot} from "react-dom/client";
import {flushSync} from "react-dom";
import {Progress,ProgressLabel,ProgressValue} from "./generated/components/progress";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const params=new URLSearchParams(location.search),style=params.get("style")||"nova",mode=params.get("mode")||"light";
const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));
const cases=[
 ["Lookup sr-Arab",["sr-Arab","fr-FR"],{localeMatcher:"lookup"}],
 ["Best fit sr-Arab",["sr-Arab","fr-FR"],{localeMatcher:"best fit"}],
 ["Lookup zh-Latn",["zh-Latn","de-DE"],{localeMatcher:"lookup"}],
 ["Best fit zh-Latn",["zh-Latn","de-DE"],{localeMatcher:"best fit"}],
 ["Arabic digits",["en-QQ-u-nu-arab","fr-FR"],{localeMatcher:"best fit"}],
 ["Unknown preference",["zz-ZZ","fr-FR"],{localeMatcher:"best fit"}],
 ["Language variant",["ca-ES-valencia"],{localeMatcher:"best fit"}],
 ["Transform extension",["en-Latn-QQ-t-de-u-nu-arab-x-widget"],{localeMatcher:"best fit"}],
] as const;
const phases=["initial","negative-zero","indeterminate","infinity"],values=[12345.67,-0,null,Infinity];
const bits=(value:number|null)=>{if(value===null)return null;const data=new DataView(new ArrayBuffer(8));data.setFloat64(0,value);return data.getBigUint64(0).toString(16).padStart(16,"0");};
function Demo(){
 const [phase,setPhase]=React.useState(0);
 (window as any).advanceMatching=()=>flushSync(()=>setPhase(index=>(index+1)%4));
 (window as any).matchingPhase=phases[phase];
 return <main className={"style-"+style+(mode==="dark"?" dark":"")}
  style={{...theme,position:"relative",width:840,height:500,background:"var(--background)",color:"var(--foreground)"}}>
  <div style={{position:"absolute",left:24,top:24,fontSize:16,lineHeight:"24px"}}>Progress · locale matching</div>
  {cases.map(([name,locale,format],index)=><Progress key={name} locale={[...locale]} format={format} value={values[phase]} data-capture={name} data-bits={bits(values[phase])||""}
   style={{position:"absolute",left:24+420*(index%2),top:92+104*Math.floor(index/2),width:372}}>
   <ProgressLabel>{name}</ProgressLabel>
   <ProgressValue>{formatted=>formatted==="indeterminate"?"":formatted}</ProgressValue>
  </Progress>)}
 </main>;
}
createRoot(document.getElementById("root")!).render(<Demo/>);
