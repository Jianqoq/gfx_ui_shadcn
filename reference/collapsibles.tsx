import * as React from "react";
import {Collapsible,CollapsibleTrigger,CollapsibleContent} from "./generated/components/collapsible";
import {Button} from "./generated/components/button";
import cases from "../tests/fixtures/collapsible-cases.json";
function Body({id,onMount}) {
 const [count,setCount]=React.useState(0);React.useEffect(()=>{onMount()},[onMount]);
 return <div data-testid={`${id}-body`} style={{display:"flex",alignItems:"center",gap:8}}><Button size="sm" data-testid={`${id}-increment`} onClick={()=>setCount(c=>c+1)}>Increment</Button><span data-testid={`${id}-counter`}>{count}</span></div>;
}
function Case({cfg,mode}) {
 const id=`${mode}-${cfg.id}`,[mounts,setMounts]=React.useState(0);
 const mounted=React.useCallback(()=>setMounts(c=>c+1),[]);
 const change=(open,details)=>{window.collapsibleEvents??=[];window.collapsibleEvents.push({id,open,reason:details.reason});if(cfg.veto)details.cancel();};
 return <Collapsible data-testid={id} data-mounts={mounts} defaultOpen={!!cfg.open} {...(cfg.controlled?{open:false}:{})} disabled={!!cfg.disabled} onOpenChange={change} style={{padding:8,borderBottom:"1px solid var(--border)"}}>
 <CollapsibleTrigger data-testid={`${id}-trigger`} {...(cfg.triggerDisabled!==undefined?{disabled:cfg.triggerDisabled}:{})}>{cfg.label}</CollapsibleTrigger>
 <CollapsibleContent data-testid={`${id}-panel`} {...(cfg.keep?{keepMounted:true}:{})} {...(cfg.found?{hiddenUntilFound:true}:{})} style={{padding:4,background:"var(--muted)"}}><Body id={id} onMount={mounted}/></CollapsibleContent>
 {cfg.found&&<Button size="xs" data-testid={`${id}-find`} style={{display:"flex",width:"fit-content",marginTop:8}} onClick={()=>document.querySelector(`[data-testid="${id}-panel"]`).dispatchEvent(new Event("beforematch"))}>Find</Button>}
 </Collapsible>;
}
export function Collapsibles({style,theme}) {
 return <div style={{display:"flex",width:920,minHeight:900}}>{["light","dark"].map(mode=><section key={mode} className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",padding:24,background:"var(--background)",color:"var(--foreground)",fontSize:14,lineHeight:"20px",display:"flex",flexDirection:"column",gap:12}}>
 <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Collapsible</h2>{cases.map(cfg=><Case key={cfg.id} cfg={cfg} mode={mode}/>)}</section>)}</div>;
}
