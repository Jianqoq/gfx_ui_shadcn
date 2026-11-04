import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {DirectionProvider} from '@base-ui/react/direction-provider';
import {Slider} from './generated/components/slider';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/slider-projection-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const spec=cases.find(c=>c.name===q.get('case'))!;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode],theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
function Scene(){
 const [props,setProps]=React.useState<any>({orientation:'horizontal',css:'ltr',context:'ltr',min:0,max:100,...spec.initial});
 React.useLayoutEffect(()=>{(window as any).updateSliderProjection=(patch:any)=>setProps((old:any)=>({...old,...patch}));},[]);
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,position:'relative',width:600,height:400,background:'var(--background)'}}>
  <DirectionProvider direction={props.context}><Slider value={props.value} min={props.min} max={props.max} orientation={props.orientation} dir={props.css} data-testid="slider" style={{position:'absolute',left:32,top:48,width:props.width,height:props.orientation==='vertical'?(props.height??200):undefined}}/></DirectionProvider>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
