import * as React from "react";
import {HoverCard,HoverCardTrigger,HoverCardContent} from "./generated/components/hover-card";
import {Button} from "./generated/components/button";
const q=new URLSearchParams(location.search);
function Body(){const [count,setCount]=React.useState(0);return <div data-testid="body" style={{display:'flex',flexDirection:'column',gap:10}}><div data-testid="title">Preview</div><div data-testid="description">Retained native content</div><Button data-testid="action" onClick={()=>setCount(v=>v+1)}>Count {count}</Button></div>;}
export function HoverCards({style,theme}) {
 const mode=q.get('mode')||'light',kind=q.get('kind')||'default';
 const [events,setEvents]=React.useState<any[]>([]),[complete,setComplete]=React.useState<boolean[]>([]),[open,setOpen]=React.useState(false),[navigations,setNavigations]=React.useState(0);
 React.useLayoutEffect(()=>{Object.entries(theme(mode)).forEach(([k,v])=>document.body.style.setProperty(k,v as string));document.body.className=`style-${style} ${mode==='dark'?'dark':''}`;document.body.style.background='var(--background)';},[style,mode]);
 React.useEffect(()=>{(window as any).hoverCardState={events,complete,navigations};},[events,complete,navigations]);
 const delay=q.has('delay')?Number(q.get('delay')):undefined, closeDelay=q.has('closeDelay')?Number(q.get('closeDelay')):undefined;
 const trigger=(id:string,x:number,y:number)=><HoverCardTrigger id={'hover-'+id} data-testid={id} href={kind==='placeholder'?undefined:'#'+id} delay={delay} closeDelay={closeDelay} onClick={e=>{e.preventDefault();setNavigations(v=>v+1)}} style={{position:'absolute',left:x,top:y,width:120,height:32,display:'flex',alignItems:'center',justifyContent:'center',borderRadius:8,background:'var(--secondary)',color:'var(--foreground)'}}>{id==='trigger'?'Preview A':'Preview B'}</HoverCardTrigger>;
 return <section style={{...theme(mode),position:'relative',width:960,height:720,background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'20px'}}>
  <HoverCard {...(kind==='controlled'?{open}:{})} onOpenChange={(value,e)=>{setEvents(a=>[...a,{open:value,reason:e.reason}]);if(kind==='veto')e.cancel();}} onOpenChangeComplete={value=>setComplete(a=>[...a,value])}>
   {trigger('trigger',100,80)}{trigger('second',700,520)}
   <HoverCardContent data-testid="content"><Body/></HoverCardContent>
  </HoverCard>
  <button data-testid="outside" style={{position:'absolute',left:24,top:300}} >Outside</button>
  <button data-testid="control" style={{position:'absolute',left:100,top:300}} onClick={()=>setOpen(v=>!v)}>Set open</button>
 </section>;
}
