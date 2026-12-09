import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {DirectionProvider} from '@base-ui/react/direction-provider';
import {ScrollArea,ScrollBar} from './generated/components/scroll-area';
import {Button} from './generated/components/button';
import cases from '../tests/fixtures/scroll-area-focus-cases.json';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';

const query=new URLSearchParams(location.search);
const style=query.get('style')??'nova';
const mode=query.get('mode')==='dark'?'dark':'light';
const fixture=cases.find(c=>c.name===(query.get('case')??'far'))!;
const dir=fixture.rtl?'rtl':'ltr';
const theme=Object.fromEntries(Object.entries(THEMES.find(t=>t.name==='neutral')!.cssVars![mode]).map(([k,v])=>[`--${k}`,v]));
const border={position:'absolute',border:'1px solid var(--border)',borderRadius:8} as const;
const content={position:'relative',boxSizing:'border-box'} as const;

function Scene(){
 const area=React.useRef<HTMLDivElement>(null);
 const [left,top,width,height]=fixture.target;
 const transform=fixture.translate?`translate(${fixture.translate[0]}px,${fixture.translate[1]}px)`:undefined;
 const target=<Button data-testid="target" style={{position:'absolute',left,top,width,height,minWidth:0,minHeight:0,padding:0,transform}}>Run</Button>;
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:540,height:320,position:'relative',background:'var(--background)',color:'var(--foreground)'}}>
  <DirectionProvider direction={dir}>
   <ScrollArea ref={area} dir={dir} data-testid="outer" style={{...border,left:24,top:24,width:240,height:160}}>
    <div data-testid="outer-body" style={{...content,width:fixture.contentWidth??360,height:520}}>
     {fixture.nested?<ScrollArea dir={dir} data-testid="inner" style={{...border,left:164,top:200,width:140,height:104}}>
      <div data-testid="inner-body" style={{...content,width:300,height:360}}>{target}</div>
      <ScrollBar orientation="horizontal"/>
     </ScrollArea>:target}
    </div>
    <ScrollBar orientation="horizontal"/>
   </ScrollArea>
  </DirectionProvider>
  <Button data-testid="setup" style={{position:'absolute',left:24,top:224}} onClick={()=>{
   if(fixture.action==='resize'){
    area.current!.querySelector<HTMLElement>('[data-testid=inner]')!.style.height='154px';
    area.current!.querySelector<HTMLElement>('[data-testid=target]')!.focus();
    return;
   }
   const viewport=area.current!.querySelector<HTMLElement>('[data-slot=scroll-area-viewport]')!;
   const [x,y]=fixture.start??[0,0];
   viewport.scrollLeft=fixture.rtl?-x:x;
   viewport.scrollTop=y;
  }}>Start</Button>
 </main>;
}

createRoot(document.getElementById('root')!).render(<Scene/>);
