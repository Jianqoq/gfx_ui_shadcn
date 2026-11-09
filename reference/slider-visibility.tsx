import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Slider} from './generated/components/slider';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light',kind=q.get('case')??'root-hidden';
function Scene(){
 const [props,setProps]=React.useState({shown:false,changed:false});
 const events=React.useRef<any[]>([]);
 React.useLayoutEffect(()=>{(window as any).visibilityPatch=(patch:any)=>setProps(p=>({...p,...patch}));(window as any).visibilityEvents=()=>events.current;});
 const hidden=!props.shown;
 return <main className={'style-'+style+(mode==='dark'?' dark':'')} style={{position:'relative',width:600,height:400}}>
  <div style={{display:kind==='ancestor-hidden'&&hidden?'none':'block'}}>
   <Slider value={props.changed?1:0} data-testid="slider" name="risk"
    style={{position:'absolute',left:32,top:64,width:kind==='zero-width'&&hidden?0:320,display:kind==='root-hidden'&&hidden?'none':undefined}}
    onValueChange={(v,d)=>events.current.push({value:v,reason:d.reason})}/>
  </div>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
