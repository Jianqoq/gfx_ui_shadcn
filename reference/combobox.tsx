import {installDocumentTheme} from './document-theme';
import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Combobox,ComboboxInput,ComboboxContent,ComboboxList,ComboboxItem,ComboboxEmpty,ComboboxChips,ComboboxChip,ComboboxChipsInput,ComboboxValue} from './generated/components/combobox';
import {Combobox as BaseCombobox} from '@base-ui/react';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const q=new URLSearchParams(location.search),style=q.get('style')??'nova',mode=q.get('mode')??'light',kind=q.get('case')??'single',multiple=kind==='multiple';
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
const items=['Apple','Banana','Blueberry','Café','Äpfel','東京都'];
installDocumentTheme(style,mode);
function Scene(){
 const [value,setValue]=React.useState<any>(multiple?['Apple']:kind==='selected'?'Apple':null),[disabled,setDisabled]=React.useState(false),[readOnly,setReadOnly]=React.useState(false),[events,setEvents]=React.useState<any[]>([]);
 const anchor=React.useRef<HTMLDivElement>(null);
 const [submits,setSubmits]=React.useState(0);
 const locales=['en-US','de-DE','sv-SE','tr','fr','ja-JP','ko-KR','ar','he'];
 const filters=locales.map(locale=>BaseCombobox.useFilter({locale}));
 React.useLayoutEffect(()=>{(window as any).readComboboxFilters=(cases:any)=>locales.map((locale,i)=>({locale,values:cases.labels.map((label:string)=>cases.queries.map((query:string)=>[filters[i].contains(label,query),filters[i].startsWith(label,query),filters[i].endsWith(label,query)]))}));},[]);
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:900,height:650,padding:24,background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'20px'}}>
  <form onSubmit={e=>{e.preventDefault();setSubmits(v=>v+1);}}><div style={{width:280}}><Combobox items={items} multiple={multiple as any} value={value} onValueChange={(v,d)=>{setValue(v);setEvents(e=>[...e,['value',v,d.reason]]);}} onInputValueChange={(v,d)=>setEvents(e=>[...e,['input',v,d.reason]])} onOpenChange={(v,d)=>setEvents(e=>[...e,['open',v,d.reason]])} disabled={disabled} readOnly={readOnly} name='fruit'>
   {multiple?<ComboboxChips ref={anchor} data-testid='chips'><ComboboxValue>{(values:string[])=>values.map(v=><ComboboxChip key={v} data-testid={`chip-${v}`}>{v}</ComboboxChip>)}</ComboboxValue><ComboboxChipsInput aria-label='Fruit' placeholder='Choose fruit' data-testid='input'/></ComboboxChips>:<ComboboxInput aria-label='Fruit' placeholder='Choose fruit' showClear data-testid='input'/>}
   <ComboboxContent anchor={multiple?anchor:undefined} data-testid='content'><ComboboxEmpty data-testid='empty'>No fruit found.</ComboboxEmpty><ComboboxList data-testid='list'>{(item:string)=><ComboboxItem key={item} value={item} disabled={item==='Banana'} data-testid={`item-${item}`}>{item}</ComboboxItem>}</ComboboxList></ComboboxContent>
  </Combobox></div></form>
  <button type='button' data-testid='outside' style={{position:'absolute',left:600,top:300}}>Outside</button>
  <button type='button' data-testid='disable' onClick={()=>setDisabled(v=>!v)} style={{position:'absolute',left:24,top:550}}>Disable</button>
  <button type='button' data-testid='readonly' onClick={()=>setReadOnly(v=>!v)} style={{position:'absolute',left:120,top:550}}>Read only</button>
  <output data-testid='state' style={{display:'none'}}>{JSON.stringify({value,disabled,readOnly,events,submits})}</output>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
