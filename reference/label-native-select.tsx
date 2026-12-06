import * as React from "react";
import {createRoot} from "react-dom/client";
import {Label} from "./generated/components/label";
import {NativeSelect,NativeSelectOption} from "./generated/components/native-select";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";

const query=new URLSearchParams(location.search);
const style=query.get("style")??"nova";
const mode=query.get("mode")??"light";
const appearance="style-"+style+(mode==="dark"?" dark":"");
const vars=THEMES.find(theme=>theme.name==="neutral")!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>["--"+key,value]));

function Scene() {
  const [phase,setPhase]=React.useState("implicit");
  React.useLayoutEffect(()=>{Object.assign(window,{setSelectLabelPhase:setPhase,selectLabelClicks:0});},[]);
  return <main className={appearance+" flex flex-col"} style={{...theme,width:480,height:240,padding:24,
    background:"var(--background)",color:"var(--foreground)"}}>
    <Label data-testid="label" htmlFor={phase==="explicit"?"fruit":undefined}>
      <span data-testid="caption">Choose fruit</span>
      <NativeSelect id="fruit" multiple={phase==="multiple"} disabled={phase==="disabled"}
        style={{display:phase==="hidden"?"none":undefined}}
        aria-label={phase==="authored_name"?"Favorite fruit":undefined}
        defaultValue={phase==="multiple"?["apple"]:"apple"}
        onClick={()=>{(window as any).selectLabelClicks++;}}>
        <NativeSelectOption value="apple">Apple</NativeSelectOption>
        <NativeSelectOption value="pear">Pear</NativeSelectOption>
      </NativeSelect>
    </Label>
    <div data-testid="blank" style={{width:160,height:22,marginTop:100}}/>
  </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
