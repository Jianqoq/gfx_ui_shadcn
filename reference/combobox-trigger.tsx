import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Combobox,ComboboxInput,ComboboxTrigger,ComboboxContent,ComboboxList,ComboboxItem,ComboboxValue} from './generated/components/combobox';
import {installDocumentTheme} from './document-theme';
import './generated/reference.css';
const params=new URLSearchParams(location.search),style=params.get('style')??'nova',mode=params.get('mode')??'light',kind=params.get('kind')??'popup';
installDocumentTheme(style,mode);const items=['Apple','Banana','Blueberry'];
function Scene(){
 const [value,setValue]=React.useState<string|null>(null),[query,setQuery]=React.useState(''),[open,setOpen]=React.useState(false);
 const [disabled,setDisabled]=React.useState(false),[readOnly,setReadOnly]=React.useState(false),[ownDisabled,setOwnDisabled]=React.useState(false),[width,setWidth]=React.useState(280),[events,setEvents]=React.useState<any[]>([]);
 React.useLayoutEffect(()=>{(window as any).triggerCommand=(command:string)=>{
  if(command==='reset'){setValue(null);setQuery('');setOpen(false);setDisabled(false);setReadOnly(false);setOwnDisabled(false);setWidth(280);setEvents([]);}
  else if(command==='disabled')setDisabled(true);
  else if(command==='readonly')setReadOnly(true);
  else if(command==='own-disabled')setOwnDisabled(true);
  else if(command==='resize')setWidth(360);
 };},[]);
 const input=<ComboboxInput aria-label='Fruit' showTrigger={false} data-testid='input'/>;
 return <main style={{width:900,height:650,padding:24,background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'20px'}}>
  <div style={{width,display:'flex',flexDirection:'column',gap:8}}><Combobox items={items} value={value} inputValue={query} open={open} disabled={disabled} readOnly={readOnly}
   onValueChange={(next,details)=>{setValue(next);setEvents(old=>[...old,['value',next,details.reason]]);}}
   onInputValueChange={(next,details)=>{setQuery(next);setEvents(old=>[...old,['input',next,details.reason]]);}}
   onOpenChange={(next,details)=>{setOpen(next);setEvents(old=>[...old,['open',next,details.reason]]);}}>
   {kind==='embedded'&&input}
   <ComboboxTrigger data-testid='trigger' aria-label='Choose fruit' disabled={ownDisabled} className='flex h-8 w-full items-center justify-between gap-2 rounded-md border border-input px-3'>
    <ComboboxValue placeholder='Choose fruit'/>
   </ComboboxTrigger>
   <ComboboxContent data-testid='content'>{kind==='popup'&&input}<ComboboxList>{item=><ComboboxItem key={item} value={item} disabled={item==='Banana'} data-testid={`item-${item}`}>{item}</ComboboxItem>}</ComboboxList></ComboboxContent>
  </Combobox></div>
  <button type='button' data-testid='outside' style={{position:'absolute',left:600,top:300}}>Outside</button>
  <output data-testid='state' style={{display:'none'}}>{JSON.stringify({value,query,open,disabled,readOnly,ownDisabled,width,events})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
