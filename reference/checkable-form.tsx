import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Checkbox} from './generated/components/checkbox';
import {Switch} from './generated/components/switch';
import {FieldSet} from './generated/components/field';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/checkable-form-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const spec=cases.find(c=>c.name===q.get('case'))! as any;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function Scene(){
 const [props,setProps]=React.useState<any>({...spec});
 const [checked,setChecked]=React.useState(!!spec.checked);
 const [events,setEvents]=React.useState<any[]>([]);
 React.useLayoutEffect(()=>{(window as any).updateCheckableForm=(patch:any)=>setProps((old:any)=>({...old,...patch}));},[]);
 const Component=spec.kind==='checkbox'?Checkbox:Switch;
 const initial=spec.controlled?{checked}:{defaultChecked:!!spec.checked};
 const options=Object.fromEntries(['value','uncheckedValue'].filter(key=>key in props).map(key=>[key,props[key]]));
 const name='fieldName' in spec?spec.fieldName:'risk';
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:400,minHeight:240,padding:24,background:'var(--background)',color:'var(--foreground)'}}>
  <form id="primary"><FieldSet disabled={!!props.fieldset}>
   <Component data-testid="control" aria-label="Risk" name={name??undefined} {...initial} {...options}
    disabled={!!props.disabled} readOnly={!!props.readOnly} required={!!props.required}
    {...(spec.kind==='checkbox'?{indeterminate:!!spec.mixed}:{})}
    onCheckedChange={(value,details)=>{setEvents(log=>[...log,{value,reason:details.reason}]);if(spec.follow)setChecked(value);if(spec.disableOnChange)setProps((old:any)=>({...old,disabled:true}));if(spec.readOnlyOnChange)setProps((old:any)=>({...old,readOnly:true}));if(spec.cancel)details.cancel();}}/>
  </FieldSet></form>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify({events,props})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
