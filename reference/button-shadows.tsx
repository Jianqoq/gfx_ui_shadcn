import * as React from "react";
import {Button} from "./generated/components/button";
const variants=["default","outline","secondary","ghost","destructive","link"] as const;
export function ButtonShadows({style,theme}) {return <div style={{display:"flex",width:1040,height:520}}>{["light","dark"].map(mode=><Panel key={mode} style={style} theme={theme} mode={mode}/>)}</div>}
function Panel({style,theme,mode}) {
  const [variant,setVariant]=React.useState<"ghost"|"outline">("ghost");
  return <section className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",padding:24,background:mode==="dark"?"#808080":"var(--background)",color:"var(--foreground)",display:"flex",flexDirection:"column",gap:16}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Button shadows</h2>
    {variants.map(variant=><div key={variant} style={{display:"flex",gap:16}}>{[false,true].map(disabled=><Button key={String(disabled)} variant={variant} disabled={disabled} data-testid={`${mode}-${variant}-${disabled?"disabled":"normal"}`}>{variant}</Button>)}</div>)}
    <div style={{display:"flex",gap:16}}><Button data-testid={`${mode}-trigger`} onClick={()=>setVariant(v=>v==="ghost"?"outline":"ghost")}>Switch recipe</Button><Button variant={variant} data-testid={`${mode}-animated`}>Animated</Button></div>
  </section>;
}
