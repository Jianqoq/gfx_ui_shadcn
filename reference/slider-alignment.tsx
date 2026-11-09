import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {DirectionProvider} from '@base-ui/react/direction-provider';
import {Slider} from './generated/components/slider';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/slider-alignment-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const spec=cases.find(c=>c.name===q.get('case'))!;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>['--'+k,v]));
function Scene(){
 const [props,setProps]=React.useState<any>({min:0,max:100,step:1,orientation:'horizontal',css:'ltr',context:'ltr',height:240,...spec.initial});
 const events=React.useRef<any[]>([]);
 React.useLayoutEffect(()=>{
  (window as any).__sliderAlignmentPatch=(patch:any)=>setProps((p:any)=>({...p,...patch}));
  (window as any).__sliderAlignmentState=()=>({value:props.value,alignment:props.alignment??'edge',events:structuredClone(events.current)});
 });
 return <main className={'style-'+style+(mode==='dark'?' dark':'')} style={{...theme,position:'relative',width:600,height:400,background:'var(--background)'}}>
  <DirectionProvider direction={props.context}><form data-testid="form">
   <Slider value={props.value} min={props.min} max={props.max} step={props.step} locale="en-US" name="allocation"
    {...(props.alignment===undefined?{}:{thumbAlignment:props.alignment})} disabled={!!props.disabled}
    orientation={props.orientation} dir={props.css} data-testid="slider"
    style={{position:'absolute',left:32,top:48,width:props.width,height:props.orientation==='vertical'?props.height:undefined}}
    onValueChange={(value,details)=>{
     events.current.push({kind:'change',value,reason:details.reason,index:details.activeThumbIndex});
     setProps((p:any)=>({...p,value}));
    }}
    onValueCommitted={(value,details)=>events.current.push({kind:'commit',value,reason:details.reason})}/>
  </form></DirectionProvider>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
