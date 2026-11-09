import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {DirectionProvider} from '@base-ui/react/direction-provider';
import {Slider} from './generated/components/slider';
import {THEMES} from '../upstream/themes';
import lifecycle from '../tests/fixtures/slider-lifecycle-cases.json';
import projection from '../tests/fixtures/slider-projection-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const cases=q.get('matrix')==='lifecycle'?lifecycle:projection;
const spec=cases.find(c=>c.name===q.get('case'))!;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>['--'+k,v]));
function Scene(){
 const [props,setProps]=React.useState<any>({orientation:'horizontal',css:'ltr',context:'ltr',min:0,max:100,...spec.initial});
 const events=React.useRef<any[]>([]);
 React.useLayoutEffect(()=>{
  (window as any).updateSliderRecovery=(patch:any)=>setProps((p:any)=>({...p,...patch}));
  (window as any).sliderRecoveryProps=()=>structuredClone(props);
  (window as any).sliderRecoveryEvents=()=>structuredClone(events.current);
 });
 return <main className={'style-'+style+(mode==='dark'?' dark':'')} style={{...theme,position:'relative',width:600,height:400,background:'var(--background)'}}>
  <DirectionProvider direction={props.context}><Slider value={props.value} min={props.min} max={props.max}
   orientation={props.orientation} dir={props.css} data-testid="slider"
   style={{position:'absolute',left:32,top:48,width:props.width,height:props.orientation==='vertical'?(props.height??200):undefined}}
   onValueChange={(value,details)=>events.current.push({kind:'change',value,reason:details.reason})}
   onValueCommitted={(value,details)=>events.current.push({kind:'commit',value,reason:details.reason})}/></DirectionProvider>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
