import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Input} from './generated/components/input';
import {Button} from './generated/components/button';
import {Field,FieldSet,FieldContent,FieldLabel} from './generated/components/field';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light',placement=q.get('case')??'direct';
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function Scene(){
 const [state,setState]=React.useState({data:false,own:false,outer:false});
 const [presses,setPresses]=React.useState(0);
 React.useLayoutEffect(()=>{(window as any).updateFieldLabel=(patch:any)=>setState(old=>({...old,...patch}));},[]);
 const target=<Input id="target" data-testid="target" aria-label="Target input" disabled={state.own}/>;
 const button=<Button data-testid="embedded" disabled={state.own} onClick={()=>setPresses(n=>n+1)}>Embedded action</Button>;
 const after=<Input data-testid="after" aria-label="After input" disabled={state.own}/>;
 const bound=<Input data-testid="bound" aria-label="Bound input" disabled={state.data}/>;
 const caption=<span data-testid="caption">Action label</span>;
 const label=<FieldLabel data-testid="label" htmlFor="target">{caption}{button}</FieldLabel>;
 const body=placement==='wrapped'?<FieldLabel data-testid="label">{caption}<Field data-disabled={state.data}>{target}{button}{after}{bound}</Field></FieldLabel>:
  <Field data-disabled={state.data}>{target}{placement==='content'?<FieldContent>{label}</FieldContent>:label}{after}{bound}</Field>;
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:600,minHeight:600,padding:24,background:'var(--background)',color:'var(--foreground)'}}>
  <FieldSet disabled={state.outer} style={{width:320}}>{body}</FieldSet>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify({state,presses})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
