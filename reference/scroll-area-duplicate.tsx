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
const orientation=horizontal?'horizontal':'vertical';

function Scene(){
 const root=React.useRef<HTMLDivElement>(null);
 return <main className={'style-'+style+(mode==='dark'?' dark':'')} style={{...vars,position:'relative',width:540,height:320,background:'var(--background)',color:'var(--foreground)'}}>
  <ScrollArea ref={root} data-testid="area" style={{position:'absolute',left:24,top:24,width:240,height:160,border:'1px solid var(--border)',borderRadius:8}}
   render={props=><div {...props}>
    {props.children}
    {horizontal&&<ScrollBar data-testid="base" orientation="horizontal"/>}
    <ScrollBar data-testid="extra" orientation={orientation} style={horizontal
     ?{left:28,right:'auto',top:83,bottom:'auto',width:136,height:20}
     :{left:'auto',right:68,top:16,bottom:'auto',width:20,height:112}}/>
   </div>}>
   <div style={{width:horizontal?640:220,height:horizontal?146:520}}/>
  </ScrollArea>
  <Button data-testid="reset" style={{position:'absolute',left:24,top:224}} onClick={()=>{
   root.current!.querySelector('[data-slot=scroll-area-viewport]')!.scrollTo(0,0);
  }}>Reset</Button>
 </main>;
}

createRoot(document.getElementById('root')!).render(<Scene/>);
