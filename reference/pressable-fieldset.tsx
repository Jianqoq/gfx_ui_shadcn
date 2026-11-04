import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'react-dom';
import {ToggleGroup,ToggleGroupItem} from './generated/components/toggle-group';
import {Accordion,AccordionItem,AccordionTrigger} from './generated/components/accordion';
import {Collapsible,CollapsibleTrigger} from './generated/components/collapsible';
import {Toggle} from './generated/components/toggle';
import {Dialog,DialogTrigger} from './generated/components/dialog';
import {FieldSet,FieldLegend} from './generated/components/field';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light';
const override=q.get('case')==='collapsible-override';
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
function CallbackProbe({name}:{name:string}){
 const [own,setOwn]=React.useState(false),[root,setRoot]=React.useState(false);
 const disable=()=>flushSync(()=>name.endsWith('root')?setRoot(true):setOwn(true));
 const item=()=>{if(name==='standalone'||name.startsWith('item-'))disable();};
 const group=()=>{if(name.startsWith('group-'))disable();};
 return name==='standalone'?<Toggle data-probe={name} disabled={own} onPressedChange={item}>Probe</Toggle>:
  <ToggleGroup disabled={root} onValueChange={group}><ToggleGroupItem data-probe={name} value="a" disabled={own} onPressedChange={item}>Probe</ToggleGroupItem></ToggleGroup>;
}
function Scene(){
 const [state,setState]=React.useState({own:false,inner:false,outer:false});
 React.useLayoutEffect(()=>{(window as any).updatePressableFieldset=(patch:any)=>setState(old=>({...old,...patch}));},[]);
 const controls=(prefix:string)=><div style={{display:'flex',flexDirection:'column',gap:12,width:320}}>
  <Accordion disabled={state.own}><AccordionItem value="one"><AccordionTrigger data-testid={`${prefix}-accordion`}>{prefix} Accordion</AccordionTrigger></AccordionItem></Accordion>
  <Collapsible disabled={state.own}><CollapsibleTrigger data-testid={`${prefix}-collapsible`} disabled={override?false:undefined}>{prefix} Collapsible</CollapsibleTrigger></Collapsible>
  <Toggle data-testid={`${prefix}-toggle`} disabled={state.own}>{prefix} Toggle</Toggle>
  <Dialog><DialogTrigger data-testid={`${prefix}-dialog`} disabled={state.own}>{prefix} Dialog</DialogTrigger></Dialog>
 </div>;
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:600,minHeight:700,padding:24,background:'var(--background)',color:'var(--foreground)'}}>
  <FieldSet disabled={state.outer}><FieldSet disabled={state.inner}>
   <FieldLegend>{controls('legend')}</FieldLegend>{controls('body')}
  </FieldSet></FieldSet>
  <div style={{display:'flex',gap:4}}>{['standalone','item-own','item-root','group-own','group-root'].map(name=><CallbackProbe key={name} name={name}/>)}</div>
  <output data-testid="state" style={{display:'none'}}>{JSON.stringify(state)}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
