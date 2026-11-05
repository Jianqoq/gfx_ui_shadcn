import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Input} from './generated/components/input';
import {Button} from './generated/components/button';
import {Field, FieldSet} from './generated/components/field';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function Scene(){
 const [state,setState]=React.useState({data:false,own:false,outer:false});
 const [events,setEvents]=React.useState({button:0,span:0,nested:0});
 const action=(name:keyof typeof events)=>()=>setEvents(old=>({...old,[name]:old[name]+1}));
 React.useLayoutEffect(()=>{(window as any).updateFieldMetadata=(patch:any)=>setState(old=>({...old,...patch}));},[]);
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:600,minHeight:600,padding:24,background:'var(--background)',color:'var(--foreground)'}}>
  <FieldSet disabled={state.outer} style={{width:320}}>
   <Field data-disabled={state.data}>
    <Input data-testid="input" aria-label="Independent input" disabled={state.own}/>
    <Button data-testid="button" disabled={state.own} onClick={action('button')}>Independent action</Button>
    <span data-testid="span" role="button" tabIndex={0} onClick={action('span')} style={{display:'block',height:32}}>Span action</span>
    <Input data-testid="bound-input" aria-label="Explicitly bound input" disabled={state.data}/>
    <Field data-disabled={false}>
     <Input data-testid="nested-input" aria-label="Nested input" disabled={state.own}/>
     <Button data-testid="nested-button" disabled={state.own} onClick={action('nested')}>Nested action</Button>
    </Field>
   </Field>
  </FieldSet>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify({state,events})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
