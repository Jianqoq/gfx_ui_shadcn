import React from "react"
import {createRoot} from "react-dom/client"
import {CardDescription} from "./generated/components/card"
import {Input} from "./generated/components/input"
import {Textarea} from "./generated/components/textarea"
import {installDocumentTheme} from "./document-theme"
import cases from "../tests/fixtures/selection-paint-cases.json"
import "./generated/reference.css"
const params=new URLSearchParams(location.search)
installDocumentTheme(params.get("style")??"nova",params.get("mode")??"light")
const c=cases.find(c=>c.id===params.get("case"))!
if(!c)throw Error("unknown selection paint case")
const style={position:"absolute",left:24,top:24,width:c.width,fontSize:c.size,lineHeight:c.line+"px",fontWeight:c.weight,
  height:"height" in c?c.height:undefined,whiteSpace:"pre-wrap",color:"rgb(23,23,23)"} as React.CSSProperties
const attrs={"data-testid":"text",style}
createRoot(document.getElementById("root")!).render(<main style={{position:"absolute",inset:0,background:"var(--background)"}}>
  <style>{'#root ::selection { background:rgb(0,105,202) !important; color:transparent !important; }'}</style>
  {c.kind==="input"?<Input {...attrs} defaultValue={c.text}/>:c.kind==="textarea"?<Textarea {...attrs} defaultValue={c.text}/>:
    <CardDescription {...attrs}>{c.rich?<>small <span style={{fontSize:22,fontWeight:700}}>BIG</span> small</>:c.text}</CardDescription>}
</main>)
