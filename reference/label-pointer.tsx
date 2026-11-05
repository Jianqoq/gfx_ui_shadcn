import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Input} from './generated/components/input';
import {Button} from './generated/components/button';
import {Label} from './generated/components/label';
import {Dialog,DialogPortal} from './generated/components/dialog';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function Scene(){
 const [state,setState]=React.useState({group:true,peer:false,own:false,override:true});
 const [presses,setPresses]=React.useState({plain:0,override:0,peer:0,portal:0});
 const action=(name:keyof typeof presses)=>()=>setPresses(old=>({...old,[name]:old[name]+1}));
 React.useLayoutEffect(()=>{(window as any).updateLabelPointer=(patch:any)=>setState(old=>({...old,...patch}));},[]);
 const themeClass=`style-${style}${mode==='dark'?' dark':''}`;
 const swatch=(name:string)=><span data-testid={name} style={{display:'block',flexShrink:0,width:16,height:16,background:'#000'}}/>;
 return <main className={themeClass} style={{...theme,width:700,minHeight:600,padding:24,display:'flex',flexDirection:'column',gap:20,background:'var(--background)',color:'var(--foreground)',cursor:'crosshair'}}>
  <Input id="target" data-testid="target" aria-label="External input" disabled={state.own} style={{width:320}}/>
  <div className="group" data-disabled={state.group} style={{width:320}}><Label data-testid="group-label" htmlFor="target" style={{flexDirection:'column',alignItems:'stretch'}}>
   <span data-testid="caption">Group label</span>{swatch('group-swatch')}
   <Button data-testid="plain" disabled={state.own} onClick={action('plain')}>Plain action</Button>
   <Button data-testid="override" disabled={state.own} style={{pointerEvents:state.override?'auto':undefined}} onClick={action('override')}>Pointer override</Button>
   <Dialog open modal={false}><DialogPortal><div className={themeClass} style={{...theme,position:'fixed',left:420,top:72,width:220,display:'flex',flexDirection:'column',gap:8}}>
    {swatch('portal-swatch')}<Button data-testid="portal" disabled={state.own} onClick={action('portal')}>Portal action</Button>
   </div></DialogPortal></Dialog>
  </Label></div>
  <div style={{width:320,display:'flex',flexDirection:'column',gap:8}}>
   <Input className="peer" data-testid="peer-input" aria-label="Peer input" disabled={state.peer}/>
   <Label data-testid="peer-label"><span data-testid="peer-caption">Peer label</span><Button data-testid="peer" disabled={state.own} onClick={action('peer')}>Peer action</Button></Label>
  </div>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify({state,presses})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
