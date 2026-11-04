import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Slider} from './generated/components/slider';
import {Button} from './generated/components/button';
import {Field, FieldLabel, FieldSet, FieldDescription} from './generated/components/field';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/slider-field-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const spec=cases.find(c=>c.name===q.get('case'))! as any;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
function Scene(){
 const [props,setProps]=React.useState<any>({disabled:!!spec.disabled,noValidate:!!spec.noValidate});
 const [events,setEvents]=React.useState<any[]>([]);
 React.useLayoutEffect(()=>{(window as any).updateSliderField=(patch:any)=>setProps((old:any)=>({...old,...patch}));},[]);
 const slider=<Slider id="risk-group" data-testid="slider" name="risk" defaultValue={spec.defaultValue}
  {...Object.fromEntries(['min','max','step'].filter(k=>k in spec).map(k=>[k,spec[k]]))} disabled={props.disabled}
  onValueChange={(value,details)=>setEvents(log=>[...log,{kind:'change',value,reason:details.reason,index:details.activeThumbIndex}])}
  onValueCommitted={(value,details)=>setEvents(log=>[...log,{kind:'commit',value,reason:details.reason}])}/>;
 const label=<span data-testid="label-text">{props.label??'Risk'}</span>;
 const description=<FieldDescription>Choose the trade risk.</FieldDescription>;
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,position:'relative',width:600,height:400,background:'var(--background)',color:'var(--foreground)'}}>
  <form id="primary" noValidate={props.noValidate} onSubmit={event=>{event.preventDefault();const entries=[...new FormData(event.currentTarget)];setEvents(log=>[...log,{kind:'submit',entries}]);}}>
   <FieldSet disabled={!!spec.fieldsetDisabled} style={{position:'absolute',left:32,top:24,width:360}}>
    {spec.wrapped?
     <FieldLabel id="risk-label" data-testid="label"><Field>{label}{slider}{description}</Field></FieldLabel>:
     <Field><FieldLabel id="risk-label" data-testid="label" htmlFor="risk-group">{label}</FieldLabel>{slider}{description}</Field>}
   </FieldSet>
   <Button type="submit" data-testid="submit" style={{position:'absolute',left:32,top:300}}>Submit</Button>
  </form>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify({events,props})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
