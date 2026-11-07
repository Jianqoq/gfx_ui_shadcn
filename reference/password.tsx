import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Input} from './generated/components/input';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
import cases from '../tests/fixtures/password-cases.json';

const query=new URLSearchParams(location.search),style=query.get('style')??'nova',mode=query.get('mode')??'light';
const spec=cases.find(item=>item.name===query.get('case'))!;
const vars=THEMES.find(theme=>theme.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([name,value])=>[`--${name}`,value]));
function Scene(){
 const [value,setValue]=React.useState(spec.value),[hidden,setHidden]=React.useState(true);
 const events=React.useRef<string[]>([]);
 React.useLayoutEffect(()=>{
  (window as any).__passwordAction=(action:string)=>{
   if(action==='toggle')setHidden(current=>!current);
   else if(action==='restore')setValue(spec.value);
   else throw new Error('Unknown action');
  };
  (window as any).__passwordState=()=>({value,hidden,events:events.current.slice()});
 });
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:600,height:240,background:'var(--background)',color:'var(--foreground)'}}>
  <form data-testid="form"><Input data-testid="password" type={hidden?'password':'text'} name="credential" aria-label="Password"
    disabled={!!spec.disabled} readOnly={!!spec.readOnly} required={!!spec.required}
    value={value} onChange={event=>{events.current.push(event.target.value);setValue(event.target.value);}}
    style={{position:'absolute',left:32,top:48,width:320}}/></form>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
