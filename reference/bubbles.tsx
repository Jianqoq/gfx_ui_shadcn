import * as React from "react";
import {BubbleGroup,Bubble,BubbleContent,BubbleReactions} from "./generated/components/bubble";
import {Message} from "./generated/components/message";
const variants=["default","secondary","muted","tinted","outline","ghost","destructive"] as const;
export function Bubbles({style,theme}) {
 const mode=new URLSearchParams(location.search).get('mode')||'light';
 return <section className={`style-${style} ${mode==='dark'?'dark':''}`} style={{...theme(mode),width:640,minHeight:840,padding:24,display:'flex',flexDirection:'column',gap:24,background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'20px'}}>
  <h2 style={{fontSize:16,lineHeight:'24px',fontWeight:500}}>Bubbles</h2>
  {new URLSearchParams(location.search).has('message-align') ? <BubbleMessageAlignment /> : <BubbleGroup data-testid="group" style={{width:520}}>{variants.flatMap((variant,i)=>['start','end'].map((align)=>{
   const id=variant+'-'+align;
   return <Bubble key={id} data-testid={id} variant={variant} align={align}>
    <BubbleContent data-testid={id+'-content'}>{variant+' / '+align}</BubbleContent>
    {i<2&&<BubbleReactions data-testid={id+'-reactions'} side={i===0?'top':'bottom'} align={align}>+2</BubbleReactions>}
   </Bubble>;
  }))}</BubbleGroup>}
 </section>;
}

function BubbleMessageAlignment() {
  return (
    <Message data-testid="alignment-message" data-slot="conversation">
      <div
        data-testid="alignment-wrapper"
        data-slot="message"
        data-align="end"
        style={{ display: "flex", flexDirection: "column", width: 240 }}
      >
        <Bubble data-testid="alignment-bubble" style={{ width: 120, height: 20 }} />
      </div>
    </Message>
  )
}
