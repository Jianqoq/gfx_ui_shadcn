import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Input} from './generated/components/input';
import {Textarea} from './generated/components/textarea';
import {Button} from './generated/components/button';
import {FieldSet, FieldLegend} from './generated/components/field';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function Scene(){
 const [state,setState]=React.useState({own:false,fieldset:false,outer:false});
 const [events,setEvents]=React.useState<string[]>([]);
 React.useLayoutEffect(()=>{(window as any).updateFieldNative=(patch:any)=>setState(old=>({...old,...patch}));},[]);
 const value=q.get('case')==='filled'?'Alpha':'';
 const controls=(prefix:string)=><div style={{display:'flex',flexDirection:'column',gap:8}}>
  <Input data-testid={`${prefix}-input`} aria-label={`${prefix} input`} name={`${prefix}-input`} defaultValue={value} disabled={state.own} required/>
  <Textarea data-testid={`${prefix}-textarea`} aria-label={`${prefix} textarea`} name={`${prefix}-textarea`} defaultValue={value} disabled={state.own} required/>
  <Button data-testid={`${prefix}-button`} type="button" disabled={state.own} onClick={()=>setEvents(log=>[...log,prefix])}>{prefix} action</Button>
 </div>;
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:600,minHeight:900,padding:24,background:'var(--background)',color:'var(--foreground)'}}>
  <form id="primary"><FieldSet disabled={state.outer}>
   <FieldSet disabled={state.fieldset}>
    <FieldLegend>{controls('legend')}</FieldLegend>
    {controls('body')}
    <span data-testid="span" role="button" tabIndex={0} onClick={()=>setEvents(log=>[...log,'span'])}>Custom span</span>
   </FieldSet>
  </FieldSet></form>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify({state,events})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
