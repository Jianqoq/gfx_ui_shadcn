import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {DirectionProvider} from '@base-ui/react/direction-provider';
import {ScrollArea,ScrollBar} from './generated/components/scroll-area';
import {Button} from './generated/components/button';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const initialCss=q.get('css')??'ltr',initialContext=q.get('context')??'ltr',barContext=q.get('bar')??'ltr';
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
function Scene(){
 const [css,setCss]=React.useState(initialCss),[context,setContext]=React.useState(initialContext),area=React.useRef<HTMLDivElement>(null);
 const viewport=()=>area.current!.querySelector('[data-slot=scroll-area-viewport]') as HTMLDivElement;
 const move=()=>{viewport().scrollLeft=(css==='rtl'?-1:1)*61;};
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} data-css={css} data-context={context} style={{...theme,width:540,height:320,position:'relative',background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'24px'}}>
  <DirectionProvider direction={context as 'ltr'|'rtl'}>
   <ScrollArea ref={area} data-testid='area' dir={css} style={{position:'absolute',left:24,top:24,width:240,height:160,border:'1px solid var(--border)',borderRadius:8}}
    render={props=><div {...props}>{props.children}<DirectionProvider direction={barContext as 'ltr'|'rtl'}><ScrollBar data-testid='horizontal' orientation='horizontal'/></DirectionProvider></div>}>
    <div data-testid='content' style={{width:360,height:520,padding:16,whiteSpace:'pre',boxSizing:'border-box',overflow:'hidden'}}>{Array.from({length:20},(_,i)=>`Observation ${String(i+1).padStart(2,'0')} \u00b7 AAPL`).join('\n')}</div>
   </ScrollArea>
  </DirectionProvider>
  <div style={{position:'absolute',left:24,top:216,display:'flex',gap:8}}>
   <Button data-testid='move' onClick={move}>Move</Button>
   <Button data-testid='context' onClick={()=>setContext(s=>s==='rtl'?'ltr':'rtl')}>Context</Button>
   <Button data-testid='rewind' onClick={()=>{viewport().scrollLeft=0;}}>Rewind</Button>
   <Button data-testid='css' onClick={()=>setCss(s=>s==='rtl'?'ltr':'rtl')}>CSS</Button>
  </div>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
