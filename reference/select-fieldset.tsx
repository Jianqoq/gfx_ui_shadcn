import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {createPortal} from 'react-dom';
import {Select,SelectTrigger,SelectValue,SelectContent,SelectItem} from './generated/components/select';
import {Checkbox} from './generated/components/checkbox';
import {FieldSet,FieldLegend} from './generated/components/field';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/select-fieldset-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const spec=cases.find(c=>c.name===q.get('case'))! as any;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
const names=['outside','legend','body','inner-legend','inner-body'];
function Scene(){
 const [state,setState]=React.useState<any>({outer:false,inner:false,own:false,triggerOwn:false,readOnly:false,...spec});
 const [targets,setTargets]=React.useState<any>({});
 const refs=React.useMemo(()=>Object.fromEntries(names.map(name=>[name,(node:HTMLElement|null)=>setTargets((old:any)=>old[name]===node?old:{...old,[name]:node})])),[]);
 React.useLayoutEffect(()=>{(window as any).updateSelectFieldset=(patch:any)=>setState((s:any)=>({...s,...patch}));},[]);
 const zone=(name:string)=><div data-zone={name} ref={refs[name]} style={{width:280,minHeight:44}}/>;
 const trigger=<SelectTrigger data-testid="trigger" aria-label="Fruit" disabled={state.triggerOwn} aria-invalid={state.invalid||undefined}
   {...(spec.native===false?{nativeButton:false,render:<span/>}:{})} style={{width:240}}><SelectValue placeholder="Choose fruit"/></SelectTrigger>;
 const name='fieldName' in spec?spec.fieldName:'fruit';
 const select=targets[spec.root]&&targets[spec.trigger]?createPortal(<Select name={name??undefined}
   multiple={!!spec.multiple} value={state.value} onValueChange={value=>setState((s:any)=>({...s,value}))}
   disabled={state.own} readOnly={state.readOnly} required={state.required} modal={false}
   open={!!spec.popup} items={['a','b','c'].map(value=>({value,label:value.toUpperCase()}))}>
   {createPortal(trigger,targets[spec.trigger])}
   <SelectContent alignItemWithTrigger={false}>
    {['a','b','c'].map(value=><SelectItem key={value} value={value}>{value.toUpperCase()}</SelectItem>)}
    {spec.popup&&<Checkbox data-testid="portal-probe" aria-label="Portal probe"/>}
   </SelectContent>
  </Select>,targets[spec.root]):null;
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:600,minHeight:540,padding:24,background:'var(--background)',color:'var(--foreground)'}}>
  <form id="primary">{zone('outside')}<FieldSet disabled={state.outer}>
   <FieldLegend>{zone('legend')}</FieldLegend>{zone('body')}
   <FieldSet disabled={state.inner}><FieldLegend>{zone('inner-legend')}</FieldLegend>{zone('inner-body')}</FieldSet>
  </FieldSet></form>{select}<output data-testid="state" style={{display:'none'}}>{JSON.stringify(state)}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
