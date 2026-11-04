import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {DirectionProvider} from '@base-ui/react/direction-provider';
import {ScrollArea,ScrollBar} from './generated/components/scroll-area';
import {Button} from './generated/components/button';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light',variant=q.get('case')??'vertical';
const rtl=variant==='rtl',horizontal=variant==='both'||rtl,initial=[horizontal?360:200,520];
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
function Scene(){
 const [content,setContent]=React.useState(initial),[size,setSize]=React.useState([240,160]);const area=React.useRef<HTMLDivElement>(null);
 const viewport=()=>area.current!.querySelector('[data-slot=scroll-area-viewport]') as HTMLDivElement;
 return <main className={`style-${style}${mode==='dark'?' dark':''}${variant==='thumb'?' forced-thumb':''}`} style={{...theme,width:540,height:320,position:'relative',background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'24px'}}>
  <style>{`.custom-scroll [data-slot=scroll-area-scrollbar][data-orientation=vertical]{width:18px;padding:3px}.custom-scroll [data-slot=scroll-area-scrollbar][data-orientation=horizontal]{height:18px;padding:3px}.forced-thumb [data-slot=scroll-area-thumb]{height:60px!important}`}</style>
  <DirectionProvider direction={rtl?'rtl':'ltr'}><ScrollArea ref={area} data-testid='area' className='custom-scroll' dir={rtl?'rtl':'ltr'} style={{position:'absolute',left:24,top:24,width:size[0],height:size[1],border:'1px solid var(--border)',borderRadius:8}}>
   <div data-testid='content' dir='ltr' style={{width:content[0],height:content[1],padding:16,whiteSpace:'pre',boxSizing:'border-box',overflow:'hidden'}}>{Array.from({length:20},(_,i)=>`Observation ${String(i+1).padStart(2,'0')} · AAPL`).join('\n')}</div>
   {horizontal&&<ScrollBar orientation='horizontal'/>}
  </ScrollArea></DirectionProvider>
  <div style={{position:'absolute',left:24,top:216,display:'flex',gap:8}}>
   <Button data-testid='move' onClick={()=>{viewport().scrollLeft=rtl?-61:61;viewport().scrollTop=137;}}>Move</Button>
   <Button data-testid='shrink' onClick={()=>setContent([120,80])}>Shrink</Button>
   <Button data-testid='grow' onClick={()=>setContent(initial)}>Grow</Button>
   <Button data-testid='resize' onClick={()=>setSize([300,190])}>Resize</Button>
  </div>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
