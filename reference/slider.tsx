import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {DirectionProvider} from '@base-ui/react/direction-provider';
import {Slider} from './generated/components/slider';
import {Button} from './generated/components/button';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/slider-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const spec=cases.find(s=>s.name===q.get('case'))! as any;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode],theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
function Scene(){
 const [value,setValue]=React.useState(spec.value),[events,setEvents]=React.useState<any[]>([]),[disabled,setDisabled]=React.useState(!!spec.disabled),[css,setCss]=React.useState(spec.css??'ltr'),[context,setContext]=React.useState(spec.context??'ltr'),[resized,setResized]=React.useState(false);
 const vertical=spec.orientation==='vertical',flip=(s:string)=>s==='rtl'?'ltr':'rtl';
 const change=(next:any,details:any)=>{
  setEvents(log=>[...log,{kind:'change',value:next,reason:details.reason,index:details.activeThumbIndex,canceled:details.reason===spec.cancel}]);
  if(details.reason===spec.cancel){details.cancel();return;}
  if(spec.controlled==='accept')setValue(next);
  else if(spec.controlled==='transform')setValue(Array.isArray(next)?next.map(n=>Math.floor(n/10)*10):Math.floor(next/10)*10);
 };
 const props={...Object.fromEntries(['defaultValue','min','max','step','largeStep','minStepsBetweenValues','thumbCollisionBehavior','orientation'].filter(k=>k in spec).map(k=>[k,spec[k]])),...(spec.controlled?{value}:{}),disabled};
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,position:'relative',width:600,height:400,background:'var(--background)',color:'var(--foreground)'}}>
  <form data-testid='form'><DirectionProvider direction={context as 'ltr'|'rtl'}><Slider {...props} name='risk' dir={css} data-testid='slider' style={{position:'absolute',left:32,top:48,width:vertical?32:resized?240:320,height:vertical?(resized?120:200):undefined}} onValueChange={change} onValueCommitted={(next,details)=>setEvents(log=>[...log,{kind:'commit',value:next,reason:details.reason}])}/></DirectionProvider></form>
  <div style={{position:'absolute',left:24,top:288,display:'flex',gap:8}}>
   <Button data-testid='context' onClick={()=>setContext(flip)}>Context</Button>
   <Button data-testid='css' onClick={()=>setCss(flip)}>CSS</Button>
   <Button data-testid='resize' onClick={()=>setResized(true)}>Resize</Button>
   <Button data-testid='disable' onClick={()=>setDisabled(s=>!s)}>Disabled</Button>
   <Button data-testid='external' onClick={()=>setValue(Array.isArray(value)?[15,85]:55)}>External</Button>
   <Button data-testid='reset' onClick={()=>document.querySelector('form')!.reset()}>Reset</Button>
  </div>
  <output data-testid='state' style={{display:'none'}}>{JSON.stringify({events,controlled:spec.controlled?value:null,css,context})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
