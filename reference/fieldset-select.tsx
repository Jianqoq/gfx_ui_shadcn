import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {NativeSelect, NativeSelectOption} from './generated/components/native-select';
import {FieldSet, FieldLegend} from './generated/components/field';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/fieldset-select-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const spec=cases.find(c=>c.name===q.get('case'))!;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function Scene(){
 const [state,setState]=React.useState({own:false,inner:false,outer:false});
 const [events,setEvents]=React.useState<string[]>([]);
 React.useLayoutEffect(()=>{(window as any).updateFieldsetSelect=(patch:any)=>setState(old=>({...old,...patch}));},[]);
 const select=(prefix:string)=><NativeSelect data-testid={prefix} aria-label={prefix} name={prefix} multiple={spec.multiple} required={spec.required} defaultValue={spec.value} disabled={state.own}
  onInput={()=>setEvents(log=>[...log,`${prefix}-input`])} onChange={()=>setEvents(log=>[...log,`${prefix}-change`])}>
  <NativeSelectOption value="">Select a fruit</NativeSelectOption>
  <NativeSelectOption value="a">Apple</NativeSelectOption>
  <NativeSelectOption value="b">Banana</NativeSelectOption>
  <NativeSelectOption value="c" disabled>Cherry</NativeSelectOption>
 </NativeSelect>;
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:600,minHeight:600,padding:24,background:'var(--background)',color:'var(--foreground)'}}>
  <form id="primary"><FieldSet disabled={state.outer}><FieldSet disabled={state.inner}>
   <FieldLegend>{select('legend')}</FieldLegend>{select('body')}
  </FieldSet></FieldSet></form>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify({state,events})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
