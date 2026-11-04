import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {ScrollArea,ScrollBar} from './generated/components/scroll-area';
import {Button} from './generated/components/button';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light',variant=q.get('case')??'horizontal';
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
function Scene(){
 const [show,setShow]=React.useState(true),[fit,setFit]=React.useState(false),area=React.useRef<HTMLDivElement>(null);
 const viewport=()=>area.current!.querySelector('[data-slot=scroll-area-viewport]') as HTMLDivElement;
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:540,height:320,position:'relative',background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'24px'}}>
  <style>{`[data-testid=area]>[data-slot=scroll-area-scrollbar]:not([data-extra]){width:18px}`}</style>
  <ScrollArea ref={area} data-testid='area' style={{position:'absolute',left:24,top:24,width:240,height:160,border:'1px solid var(--border)',borderRadius:8}}
   render={props=><div {...props}>{props.children}{variant==='vertical'&&<ScrollBar data-extra='base' orientation='horizontal' style={{height:22}}/>}{show&&<ScrollBar data-extra='part' orientation={variant==='vertical'?'vertical':'horizontal'} style={variant==='vertical'?{width:26}:{height:22}}/>}</div>}>
   <div data-testid='content' style={{width:fit?120:360,height:fit?80:520,padding:16,whiteSpace:'pre',boxSizing:'border-box',overflow:'hidden'}}>{Array.from({length:20},(_,i)=>`Observation ${String(i+1).padStart(2,'0')} \u00b7 AAPL`).join('\n')}</div>
  </ScrollArea>
  <div style={{position:'absolute',left:24,top:216,display:'flex',gap:8}}>
   <Button data-testid='move' onClick={()=>{viewport().scrollLeft=61;viewport().scrollTop=137;}}>Move</Button>
   <Button data-testid='toggle' onClick={()=>setShow(s=>!s)}>Toggle</Button>
   <Button data-testid='fit' onClick={()=>setFit(true)}>Fit</Button>
   <Button data-testid='grow' onClick={()=>setFit(false)}>Grow</Button>
  </div>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
