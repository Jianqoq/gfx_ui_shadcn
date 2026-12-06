import {createRoot} from "react-dom/client";
import {Label} from "./generated/components/label";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";

const query=new URLSearchParams(location.search);
const style=query.get("style")??"nova", mode=query.get("mode")??"light";
const vars=THEMES.find(theme=>theme.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));
const samples=[
 ["arabic","Buy بيع 12.5"],
 ["hebrew","Buy קנה 12.5"],
 ["han","买入 BTC 12.5"],
 ["punctuation","USD سعر (12.5)"],
];
createRoot(document.getElementById("root")!).render(
 <main className={"style-"+style+(mode==="dark"?" dark":"")+" flex gap-6 p-6"}
  style={{...theme,width:504,height:176,background:"var(--background)",color:"var(--foreground)"}}>
  {(["ltr","rtl"] as const).map(direction=>
   <section dir={direction} key={direction} className="flex flex-col gap-3" style={{width:216}}>
    {samples.map(([caseId,text])=>
     <Label key={caseId}><span data-case={direction+"-"+caseId}>{text}</span></Label>
    )}
   </section>
  )}
 </main>
);
