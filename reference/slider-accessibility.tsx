import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Slider} from './generated/components/slider';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/slider-accessibility-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const spec=cases.find(c=>c.name===q.get('case'))!;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>['--'+k,v]));
function Scene(){
 const [props,setProps]=React.useState<any>({orientation:'horizontal',labelText:'Trade risk',descriptionText:'Choose allocation.',...spec.initial});
 const events=React.useRef<any[]>([]);
 React.useLayoutEffect(()=>{
  (window as any).__sliderAccessibilityPatch=(patch:any)=>setProps((p:any)=>({...p,...patch}));
  (window as any).__sliderAccessibilityState=()=>({value:props.value,events:structuredClone(events.current)});
 });
 return <main className={'style-'+style+(mode==='dark'?' dark':'')} style={{...theme,position:'relative',width:600,height:400,background:'var(--background)',color:'var(--foreground)'}}>
  <span id="label-a" style={{position:'absolute',left:32,top:12,fontSize:14,lineHeight:'20px'}}>{props.labelText}</span>
  <span id="label-b" style={{position:'absolute',left:200,top:12,fontSize:14,lineHeight:'20px'}}>Allocation</span>
  <span id="desc-a" style={{position:'absolute',left:32,top:300,fontSize:14,lineHeight:'20px'}}>{props.descriptionText}</span>
  <span id="desc-b" style={{position:'absolute',left:32,top:330,fontSize:14,lineHeight:'20px'}}>Percent of account.</span>
  <form data-testid="form"><Slider id="risk" data-testid="slider" value={props.value}
    aria-label={props.label} aria-labelledby={props.labels?.join(' ')} aria-describedby={props.descriptions?.join(' ')}
    name="allocation" locale="en-US" disabled={!!props.disabled} orientation={props.orientation}
    style={{position:'absolute',left:32,top:64,width:props.orientation==='vertical'?32:320,height:props.orientation==='vertical'?200:undefined}}
    onValueChange={(value,details)=>events.current.push({kind:'change',value,reason:details.reason,index:details.activeThumbIndex})}
    onValueCommitted={(value,details)=>events.current.push({kind:'commit',value,reason:details.reason})}/></form>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
