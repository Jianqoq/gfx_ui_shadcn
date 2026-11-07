import React from "react";
import {Kbd,KbdGroup} from "./generated/components/kbd";
import {Button} from "./generated/components/button";
import {Command} from "lucide-react";

export function KbdComposition({style,mode,tokens}) {
  const [tooltip,setTooltip]=React.useState(true);
  const [actions,setActions]=React.useState(0);
  const text={fontSize:16,lineHeight:"24px",fontWeight:500};
  return <main className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...tokens,width:480,height:360,padding:24,display:"flex",flexDirection:"column",alignItems:"flex-start",gap:16,background:"var(--background)",color:"var(--foreground)",fontSize:14,lineHeight:"20px"}}>
    <h2 style={text}>Keyboard hints</h2>
    <KbdGroup data-testid="group"><Kbd data-testid="ctrl">Ctrl</Kbd><span data-testid="join-first">+</span><Kbd>Shift</Kbd><span data-testid="join-second">+</span><Kbd>K</Kbd></KbdGroup>
    <Kbd data-testid="command"><Command/>K</Kbd>
    <Kbd data-testid="composed"><span data-testid="literal">Alt</span><span style={{display:"flex",alignItems:"center"}}><Command data-testid="nested"/></span><Command data-testid="authored" style={{width:20,height:10,color:"rgb(234,87,56)"}}/></Kbd>
    <div data-testid="context" data-slot={tooltip?"tooltip-content":undefined} style={{width:200,height:36,padding:8,display:"flex",alignItems:"center",background:"var(--foreground)"}}><Kbd data-testid="tooltip">Esc</Kbd></div>
    <Kbd data-testid="controls" style={{height:32}}><Button data-testid="inert" size="xs" onClick={()=>setActions(n=>n+1)}>Inert</Button><Button data-testid="active" size="xs" className="pointer-events-auto" onClick={()=>setActions(n=>n+1)}>Active</Button></Kbd>
    <Button data-testid="toggle" size="sm" onClick={()=>setTooltip(value=>!value)}>Toggle context</Button>
    <span data-testid="actions" style={{fontSize:12,lineHeight:"16px"}}>{actions}</span>
  </main>;
}
