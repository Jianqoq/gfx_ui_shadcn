import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Combobox,ComboboxChips,ComboboxChip,ComboboxChipsInput,ComboboxValue,ComboboxContent,ComboboxList,ComboboxItem,useComboboxAnchor} from './generated/components/combobox';
import {DirectionProvider} from '@base-ui/react/direction-provider';
import {installDocumentTheme} from './document-theme';
import './generated/reference.css';
const params=new URLSearchParams(location.search),style=params.get('style')??'nova',mode=params.get('mode')??'light',direction=params.get('direction')??'ltr';
const items=['Apple','Blueberry','Café'];
installDocumentTheme(style,mode);
function Scene(){
 const [value,setValue]=React.useState(['Apple','Blueberry']),[query,setQuery]=React.useState(''),[open,setOpen]=React.useState(false);
 const [disabled,setDisabled]=React.useState(false),[readOnly,setReadOnly]=React.useState(false),[veto,setVeto]=React.useState(false),[width,setWidth]=React.useState(280),[events,setEvents]=React.useState<any[]>([]);
 const anchor=useComboboxAnchor();
 React.useLayoutEffect(()=>{(window as any).chipsCommand=(command:string)=>{
  if(command==='reset'){setValue(['Apple','Blueberry']);setQuery('');setOpen(false);setDisabled(false);setReadOnly(false);setVeto(false);setWidth(280);setEvents([]);}
  else if(command==='veto')setVeto(true);
  else if(command==='readonly')setReadOnly(true);
  else if(command==='disabled')setDisabled(true);
  else if(command==='narrow')setWidth(140);
 };},[]);
 return <main style={{width:900,height:650,padding:24,background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'20px'}}>
  <DirectionProvider direction={direction as 'ltr'|'rtl'}><div style={{width}}>
   <Combobox multiple items={items} value={value} inputValue={query} open={open} disabled={disabled} readOnly={readOnly}
    onValueChange={(next,details)=>{setEvents(old=>[...old,['value',next,details.reason]]);if(veto)details.cancel();else setValue(next);}}
    onInputValueChange={(next,details)=>{setQuery(next);setEvents(old=>[...old,['input',next,details.reason]]);}}
    onOpenChange={(next,details)=>{setOpen(next);setEvents(old=>[...old,['open',next,details.reason]]);}}>
    <ComboboxChips ref={anchor} data-testid='chips'>
     <ComboboxValue>{values=>values.map(value=><ComboboxChip key={value} data-testid={`chip-${value}`}>{value}</ComboboxChip>)}</ComboboxValue>
     <ComboboxChipsInput aria-label='Fruit' placeholder='Choose fruit' data-testid='input'/>
    </ComboboxChips>
    <ComboboxContent anchor={anchor} data-testid='content'><ComboboxList>{item=><ComboboxItem key={item} value={item} data-testid={`item-${item}`}>{item}</ComboboxItem>}</ComboboxList></ComboboxContent>
   </Combobox>
  </div></DirectionProvider>
  <output data-testid='state' style={{display:'none'}}>{JSON.stringify({value,query,open,disabled,readOnly,veto,width,events})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
