import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Slider} from './generated/components/slider';
import {Button} from './generated/components/button';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/slider-paint-cases.json';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const spec=cases.find(c=>c.name===q.get('case'))!;
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode],theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
function Scene(){
 const [disabled,setDisabled]=React.useState(!!spec.disabled);
 React.useLayoutEffect(()=>{(window as any).setSliderPaintDisabled=setDisabled;},[]);
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,position:'relative',width:600,height:400,background:'var(--background)',color:'var(--foreground)'}}>
  <Button data-testid="before" style={{position:'absolute',left:24,top:240}}>Before</Button>
  <Slider defaultValue={spec.defaultValue} disabled={disabled} data-testid="slider" style={{position:'absolute',left:32,top:48,width:320}}/>
  <Button data-testid="after" style={{position:'absolute',left:120,top:240}}>After</Button>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
