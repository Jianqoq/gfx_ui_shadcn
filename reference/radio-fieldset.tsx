import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {RadioGroup,RadioGroupItem} from './generated/components/radio-group';
import {FieldSet,FieldLegend} from './generated/components/field';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/radio-fieldset-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const spec=cases.find(c=>c.name===q.get('case'))! as any;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function Scene(){
 const [events,setEvents]=React.useState<string[]>([]);
 const [state,setState]=React.useState<any>({outer:false,inner:false,ownA:false,ownB:false,group:false,readOnly:false,...spec});
 React.useLayoutEffect(()=>{(window as any).updateRadioFieldset=(patch:any)=>setState((s:any)=>({...s,...patch}));},[]);
 const item=(value:string)=><RadioGroupItem key={value} data-testid={`radio-${value}`} value={value} aria-label={value}
   disabled={!!state[`own${value.toUpperCase()}`]} {...(spec.native?{nativeButton:true,render:<button type="button"/>}:{})}/>;
 const a=item('a'),b=item('b'),c=item('c');
 const contents=spec.split?<><FieldSet disabled={state.inner}><FieldLegend>{a}</FieldLegend>{b}</FieldSet>{c}</>:<>{a}{b}{c}</>;
 const name='fieldName' in spec?spec.fieldName:'account';
 const group=<RadioGroup data-testid="group" name={name??undefined} {...(spec.callback?{defaultValue:spec.value}:{value:state.value})} required={state.required}
   disabled={state.group} readOnly={state.readOnly} onValueChange={value=>{
    setEvents(old=>[...old,value]);
    if(spec.callback)setState((s:any)=>({...s,...(spec.callback==='disable'?{group:true}:{readOnly:true})}));
    else setState((s:any)=>({...s,value}));
   }}>{contents}</RadioGroup>;
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:400,minHeight:300,padding:24,background:'var(--background)',color:'var(--foreground)'}}>
  <form id="primary"><FieldSet disabled={state.outer}><FieldLegend>{spec.legend?group:'Accounts'}</FieldLegend>{spec.legend?null:group}</FieldSet></form>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify({...state,events})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
