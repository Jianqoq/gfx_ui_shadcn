import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Slider} from './generated/components/slider';
import {Button} from './generated/components/button';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/slider-form-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const spec=cases.find(c=>c.name===q.get('case'))! as any;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode],theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
function Scene(){
 const [props,setProps]=React.useState<any>({min:0,max:100,step:1,name:spec.fieldName??'risk',form:'primary',disabled:!!spec.disabled,...Object.fromEntries(['min','max','step'].filter(k=>k in spec).map(k=>[k,spec[k]]))});
 const [value,setValue]=React.useState(spec.value),[events,setEvents]=React.useState<any[]>([]);
 React.useLayoutEffect(()=>{(window as any).updateSliderForm=(patch:any)=>setProps((old:any)=>({...old,...patch}));},[]);
 const change=(next:any,details:any)=>{setEvents(log=>[...log,{kind:'change',value:next,reason:details.reason,index:details.activeThumbIndex,canceled:false}]);if(spec.controlled==='accept')setValue(next);};
 const reset=(id:string)=>{setEvents(log=>[...log,{kind:'reset',owner:id}]);};
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,position:'relative',width:600,height:400,background:'var(--background)',color:'var(--foreground)'}}>
  <form id="primary" onReset={()=>reset('primary')}/><form id="other" onReset={()=>reset('other')}/>
  <Slider {...props} defaultValue={spec.defaultValue} {...(spec.controlled?{value}:{})} data-testid="slider" style={{position:'absolute',left:32,top:48,width:320}} onValueChange={change} onValueCommitted={(next,details)=>setEvents(log=>[...log,{kind:'commit',value:next,reason:details.reason}])}/>
  <div style={{position:'absolute',left:24,top:288,display:'flex',gap:8}}>
   <Button data-testid="native-reset" onClick={()=>(document.getElementById(props.form) as HTMLFormElement).reset()}>Reset</Button>
  </div>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify({events,controlled:spec.controlled?value:null,props})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
