import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Button} from './generated/components/button';
import {Input} from './generated/components/input';
import {Checkbox} from './generated/components/checkbox';
import {FieldSet,FieldLegend} from './generated/components/field';
import {DirectionProvider,useDirection} from './generated/components/direction';
import {Dialog,DialogPortal} from './generated/components/dialog';
import {Popover,PopoverTrigger,PopoverContent} from './generated/components/popover';
import {HoverCard,HoverCardTrigger,HoverCardContent} from './generated/components/hover-card';
import {Tooltip,TooltipProvider,TooltipTrigger,TooltipContent} from './generated/components/tooltip';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light',kind=q.get('case')??'dialog';
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
function Pair({prefix,own,onPress}:{prefix:string,own:boolean,onPress:()=>void}){
 const direction=useDirection();
 return <div style={{display:'flex',flexDirection:'column',gap:8,width:220}}>
  <span data-direction={prefix}>{direction}</span>
  <Button data-control data-testid={`${prefix}-button`} disabled={own} onClick={onPress}>{prefix} action</Button>
  <Input data-control data-testid={`${prefix}-input`} aria-label={`${prefix} input`} disabled={own} defaultValue="Alpha"/>
 </div>;
}
function Scene(){
 const [state,setState]=React.useState({host:true,local:false,own:false,direction:'rtl'});
 const [span,setSpan]=React.useState(0),[portal,setPortal]=React.useState(0),[checked,setChecked]=React.useState(false);
 React.useLayoutEffect(()=>{(window as any).updatePortalFieldset=(patch:any)=>setState(old=>({...old,...patch}));},[]);
 const pair=(prefix:string)=><Pair prefix={prefix} own={state.own} onPress={()=>setPortal(n=>n+1)}/>;
 const body=<div data-panel style={{display:'flex',flexDirection:'column',gap:12,padding:8,width:236,background:'var(--background)',color:'var(--foreground)'}}>
  {pair('plain')}<FieldSet disabled={state.local}><FieldLegend>{pair('legend')}</FieldLegend>{pair('body')}</FieldSet>
 </div>;
 const anchor={position:'fixed',left:420,top:32,width:60,height:32} as React.CSSProperties;
 const content=kind==='dialog'?<Dialog open modal={false}><DialogPortal><div style={{...theme,position:'fixed',left:320,top:72}}>{body}</div></DialogPortal></Dialog>:
  kind==='popover'?<Popover open><PopoverTrigger style={anchor}>Anchor</PopoverTrigger><PopoverContent align="center">{body}</PopoverContent></Popover>:
  kind==='hover-card'?<HoverCard open><HoverCardTrigger style={anchor}>Anchor</HoverCardTrigger><HoverCardContent align="center">{body}</HoverCardContent></HoverCard>:
  <TooltipProvider><Tooltip open><TooltipTrigger style={anchor}>Anchor</TooltipTrigger><TooltipContent side="bottom">{body}</TooltipContent></Tooltip></TooltipProvider>;
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:700,minHeight:820,padding:24,background:'var(--background)',color:'var(--foreground)'}}>
  <DirectionProvider direction={state.direction as 'ltr'|'rtl'}><FieldSet disabled={state.host}>
   <div style={{display:'flex',flexDirection:'column',gap:16,width:220}}>
    {pair('outside')}
    <span data-control data-testid="outside-span" role="button" tabIndex={0} onClick={()=>setSpan(n=>n+1)}>Span action</span>
    <Checkbox data-control data-testid="outside-checkbox" aria-label="Outside checkbox" name="outside-checkbox" checked={checked} onCheckedChange={setChecked}/>
   </div>{content}
  </FieldSet></DirectionProvider>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify({state,span,portal,checked})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
