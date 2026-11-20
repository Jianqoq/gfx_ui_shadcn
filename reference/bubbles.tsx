import * as React from "react";
import {BubbleGroup,Bubble,BubbleContent,BubbleReactions} from "./generated/components/bubble";
import {Message} from "./generated/components/message";
import {Button} from "./generated/components/button";
const variants=["default","secondary","muted","tinted","outline","ghost","destructive"] as const;
export function Bubbles({style,theme}) {
 const query = new URLSearchParams(location.search);
 const mode = query.get("mode") || "light";
 let preview;
 if (query.has("reaction-stacking")) {
   preview = <BubbleReactionStack side={query.get("side") === "top" ? "top" : "bottom"} />;
 } else if (query.has("reaction-padding")) {
   preview = <BubbleReactionPadding />;
 } else if (query.has("message-align")) {
   preview = <BubbleMessageAlignment />;
 }
 return <section className={`style-${style} ${mode==='dark'?'dark':''}`} style={{...theme(mode),width:640,minHeight:840,padding:24,display:'flex',flexDirection:'column',gap:24,background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'20px'}}>
  <h2 style={{fontSize:16,lineHeight:'24px',fontWeight:500}}>Bubbles</h2>
  {preview ?? <BubbleGroup data-testid="group" style={{width:520}}>{variants.flatMap((variant,i)=>['start','end'].map((align)=>{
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

function BubbleReactionStack({ side }) {
  return (
    <div style={{ padding: 50, width: 340, height: 240 }}>
      <Bubble style={{ width: 180, height: 80 }}>
        <BubbleReactions side={side}>
          <Button data-testid="stack-reaction" style={{ width: 52, height: 28 }}>Like</Button>
        </BubbleReactions>
        <Button
          data-testid="stack-cover"
          style={{ position: "absolute", top: -36, left: 0, width: 180, height: 156 }}
        >Cover</Button>
      </Bubble>
    </div>
  )
}

function BubbleReactionPadding() {
  return (
    <Bubble>
      <BubbleContent>Message</BubbleContent>
      <BubbleReactions data-testid="reaction-padding">
        <span role="button" data-slot="button">Impostor</span>
        <div data-testid="reaction-child-wrapper">
          <Button data-testid="actual-reaction">Like</Button>
        </div>
      </BubbleReactions>
      <div data-testid="outside-reactions" />
    </Bubble>
  )
}
