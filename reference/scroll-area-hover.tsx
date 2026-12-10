import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {ScrollArea,ScrollBar} from './generated/components/scroll-area';
import {Button} from './generated/components/button';
import cases from '../tests/fixtures/scroll-area-hover-cases.json';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';

const query=new URLSearchParams(location.search);
const style=query.get('style')??'nova';
const mode=query.get('mode')==='dark'?'dark':'light';
const fixture=cases.find(c=>c.name===(query.get('case')??'move'))!;
const theme=Object.fromEntries(Object.entries(THEMES.find(t=>t.name==='neutral')!.cssVars![mode]).map(([k,v])=>[`--${k}`,v]));
const area={position:'absolute',border:'1px solid var(--border)',borderRadius:8} as const;

function Scene(){
 const [index,setIndex]=React.useState(0);
 const step=fixture.steps[index];
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:540,height:320,position:'relative',background:'var(--background)',color:'var(--foreground)'}}>
  <ScrollArea data-testid="outer" style={{...area,left:step.left??24,top:24,width:step.width??240,height:160,visibility:step.hidden?'hidden':undefined,display:step.collapsed?'none':undefined}}>
   <div data-testid="content" style={{position:'relative',width:360,height:520}}>
    {step.inner!==undefined&&<ScrollArea data-testid="inner" style={{...area,left:step.inner,top:26,width:80,height:100}}>
     <div style={{width:145,height:180}}/>
     <ScrollBar orientation="horizontal"/>
    </ScrollArea>}
   </div>
   <ScrollBar orientation="horizontal"/>
  </ScrollArea>
  <div data-testid="cover" style={{position:'absolute',left:step.cover_left??168,top:44,width:168,height:108,background:'var(--muted)',visibility:step.cover?'visible':'hidden',pointerEvents:step.cover??'none'}}/>
  <Button data-testid="driver" style={{position:'absolute',left:24,top:step.driver_top??224}} onClick={()=>setIndex(i=>(i+1)%fixture.steps.length)}>Advance</Button>
 </main>;
}

createRoot(document.getElementById('root')!).render(<Scene/>);
