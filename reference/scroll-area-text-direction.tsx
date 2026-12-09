import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {DirectionProvider} from '@base-ui/react/direction-provider';
import {ScrollArea,ScrollBar} from './generated/components/scroll-area';
import {Button} from './generated/components/button';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light',variant=q.get('case')??'rtl-inherit';
const parts=variant.split('-'),initialCss=parts[0],alignment=parts[1]==='body'?'inherit':parts[1],bodyDir=parts[1]==='body'?parts[2]:undefined;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
const copy=['AAPL 42.50 USD','BTC 63,420.50 USDT','Net P&L +84.00 USD'].join('\n');
function Scene(){
 const [css,setCss]=React.useState(initialCss),[context,setContext]=React.useState(initialCss==='rtl'?'ltr':'rtl'),[size,setSize]=React.useState([240,160]),[,read]=React.useState(0),area=React.useRef<HTMLDivElement>(null);
 const viewport=()=>area.current!.querySelector('[data-slot=scroll-area-viewport]') as HTMLDivElement;
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:540,height:320,position:'relative',background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'24px'}}>
  <DirectionProvider direction={context as 'ltr'|'rtl'}><ScrollArea ref={area} data-testid='area' dir={css} style={{position:'absolute',left:24,top:24,width:size[0],height:size[1],border:'1px solid var(--border)',borderRadius:8}}>
   <div data-testid='body' dir={bodyDir} style={{width:360,height:520,padding:16,whiteSpace:'pre',boxSizing:'border-box',overflow:'hidden',textAlign:alignment==='inherit'?undefined:alignment as React.CSSProperties['textAlign']}}>{copy}</div>
   <ScrollBar orientation='horizontal'/>
  </ScrollArea></DirectionProvider>
  <div style={{position:'absolute',left:24,top:216,display:'flex',gap:8}}>
   <Button data-testid='move' onClick={()=>{viewport().scrollLeft=(css==='rtl'?-1:1)*61;viewport().scrollTop=37;}}>Move</Button>
   <Button data-testid='context' onClick={()=>setContext(s=>s==='rtl'?'ltr':'rtl')}>Context</Button>
   <Button data-testid='resize' onClick={()=>setSize([280,180])}>Resize</Button>
   <Button data-testid='css' onClick={()=>setCss(s=>s==='rtl'?'ltr':'rtl')}>CSS</Button>
   <Button data-testid='read' onClick={()=>read(n=>n+1)}>Read</Button>
  </div>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
