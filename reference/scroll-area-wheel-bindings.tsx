import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {ScrollArea,ScrollBar} from './generated/components/scroll-area';
import {Button} from './generated/components/button';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';

const query=new URLSearchParams(location.search);
const mode=query.get('mode')==='dark'?'dark':'light';
const style=query.get('style')??'nova';
const horizontal=query.get('axis')==='horizontal';
const vars=Object.fromEntries(Object.entries(THEMES.find(t=>t.name==='neutral')!.cssVars![mode]).map(([key,value])=>['--'+key,value]));

function Scene(){
 const [extra,setExtra]=React.useState(query.get('mount')==='remount');
 const root=React.useRef<HTMLDivElement>(null);
 const reset=(edge?:number)=>{
  const viewport=root.current!.querySelector<HTMLElement>('[data-slot=scroll-area-viewport]')!;
  const max=edge===undefined?0:horizontal?viewport.scrollWidth-viewport.clientWidth:viewport.scrollHeight-viewport.clientHeight;
  const offset=edge===undefined?0:max-edge;
  viewport.scrollTo(horizontal?offset:0,horizontal?0:offset);
 };
 return <main className={'style-'+style+(mode==='dark'?' dark':'')} style={{...vars,position:'relative',width:540,height:320,background:'var(--background)',color:'var(--foreground)'}}>
  <ScrollArea ref={root} data-testid="area" style={{position:'absolute',left:24,top:24,width:240,height:160,border:'1px solid var(--border)',borderRadius:8}}
   render={props=><div {...props}>
    {props.children}
    {horizontal&&<ScrollBar data-testid="base" orientation="horizontal"/>}
    {extra&&<ScrollBar data-testid="extra" orientation={horizontal?'horizontal':'vertical'} style={horizontal
     ?{left:28,right:'auto',top:83,bottom:'auto',width:136,height:20}
     :{left:'auto',right:68,top:16,bottom:'auto',width:20,height:112}}/>}
   </div>}>
   <div style={{width:horizontal?640:220,height:horizontal?146:520}}/>
  </ScrollArea>
  <div style={{position:'absolute',left:24,top:224,display:'flex',gap:8}}>
   <Button data-testid="reset" onClick={()=>reset()}>Reset</Button>
   <Button data-testid="near-end" onClick={()=>reset(20)}>Near end</Button>
   <Button data-testid="at-end" onClick={()=>reset(0)}>End</Button>
   <Button data-testid="toggle" onClick={()=>setExtra(show=>!show)}>Toggle extra</Button>
  </div>
 </main>;
}

createRoot(document.getElementById('root')!).render(<Scene/>);
