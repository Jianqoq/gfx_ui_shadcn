import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'react-dom';
import {MessageScroller,MessageScrollerProvider,MessageScrollerViewport,MessageScrollerContent,MessageScrollerItem,MessageScrollerButton,useMessageScroller,useMessageScrollerScrollable,useMessageScrollerVisibility} from './generated/components/message-scroller';
import {installDocumentTheme} from './document-theme';
import './generated/reference.css';
const params=new URLSearchParams(location.search);installDocumentTheme(params.get('style')??'nova',params.get('mode')??'light');
type Row={id:string,height:number,anchor:boolean};
const initial=():Row[]=>Array.from({length:8},(_,i)=>({id:`m${i+1}`,height:64,anchor:i===2||i===6}));
function Probe({command}:{command:(name:string)=>unknown}){
 const api=useMessageScroller(),scrollable=useMessageScrollerScrollable(),visibility=useMessageScrollerVisibility();
 React.useLayoutEffect(()=>{
  (window as any).scrollerState={scrollable,visibility};
  (window as any).scrollerCommand=(name:string)=>{
   let result:unknown;
   if(name==='start')result=api.scrollToStart({behavior:'instant'});
   else if(name==='end')result=api.scrollToEnd({behavior:'instant'});
   else if(name==='middle')result=api.scrollToMessage('m3',{align:'start',behavior:'instant'});
   else if(name==='nearest')result=api.scrollToMessage('m3',{align:'nearest',behavior:'instant'});
   else if(name==='unknown')result=api.scrollToMessage('missing',{behavior:'instant'});
   else result=command(name);
   (window as any).scrollerResult=result??null;
  };
 },[api,scrollable,visibility,command]);
 return null;
}
function Scene(){
 const [rows,setRows]=React.useState(initial),[height,setHeight]=React.useState(240),[epoch,setEpoch]=React.useState(0);
 const [opening,setOpening]=React.useState<'start'|'end'|'last-anchor'>('end'),[auto,setAuto]=React.useState(false);
 const serial=React.useRef(9);
 const command=React.useCallback((name:string)=>{
  if(name==='prepend')flushSync(()=>setRows(r=>[{id:'older',height:48,anchor:false},...r]));
  else if(name==='append'||name==='append-anchor')flushSync(()=>setRows(r=>[...r,{id:`m${serial.current++}`,height:64,anchor:name==='append-anchor'}]));
  else if(name==='grow')flushSync(()=>setRows(r=>r.map((v,i)=>i===r.length-1?{...v,height:v.height+96}:v)));
  else if(name==='resize')flushSync(()=>setHeight(320));
  else if(['reset-start','reset-follow','reset-anchor','reset-empty'].includes(name))flushSync(()=>{
   setRows(name==='reset-empty'?[]:initial());setHeight(240);serial.current=9;
   setAuto(name==='reset-follow');setOpening(name==='reset-start'?'start':name==='reset-anchor'?'last-anchor':'end');setEpoch(e=>e+1);
  });
  else throw Error(`Unknown scroller command ${name}`);
 },[]);
 return <main style={{width:900,height:650,padding:24,background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'20px'}}>
 <MessageScrollerProvider key={epoch} autoScroll={auto} defaultScrollPosition={opening}>
  <Probe command={command}/>
  <MessageScroller data-testid='root' style={{width:520,height}}>
   <MessageScrollerViewport data-testid='viewport'>
    <MessageScrollerContent data-testid='content' style={{padding:12,gap:8}}>
     {rows.map(row=><MessageScrollerItem key={row.id} messageId={row.id} scrollAnchor={row.anchor} data-testid={`row-${row.id}`} style={{height:row.height,padding:'12px',border:'1px solid var(--border)',borderRadius:8,background:'var(--muted)'}}>{row.id}</MessageScrollerItem>)}
    </MessageScrollerContent>
   </MessageScrollerViewport>
   <MessageScrollerButton data-testid='button-start' direction='start' behavior='instant'/>
   <MessageScrollerButton data-testid='button-end' behavior='instant'/>
  </MessageScroller>
 </MessageScrollerProvider></main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
