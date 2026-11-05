import {installDocumentTheme} from './document-theme';
import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Combobox,ComboboxInput,ComboboxChipsInput,ComboboxContent,ComboboxList,ComboboxItem,useComboboxAnchor} from './generated/components/combobox';
import {THEMES} from '../upstream/themes';
import './generated/reference.css';
const query=new URLSearchParams(location.search),style=query.get('style')??'nova',mode=query.get('mode')??'light',bare=query.get('kind')==='bare';
const vars=THEMES.find(t=>t.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([k,v])=>[`--${k}`,v]));
const items=['Apple','Banana','Blueberry'];
installDocumentTheme(style,mode);
function Scene(){
 const anchor=useComboboxAnchor();const [size,setSize]=React.useState([320,72]);const [offset,setOffset]=React.useState([0,0]);
 React.useLayoutEffect(()=>{(window as any).anchorCommand=(name:string)=>{
   if(name==='resize')setSize([360,84]);else if(name==='move')setOffset([72.25,16.5]);
   else if(name==='reset'){setSize([320,72]);setOffset([0,0]);}
 };},[]);
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:900,height:650,padding:24,background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'20px'}}>
  <Combobox items={items} defaultValue='Apple'>
   <div ref={anchor} data-testid='anchor' style={{width:size[0],height:size[1],transform:`translate(${offset[0]}px,${offset[1]}px)`}}>
    <div style={{width:280,display:bare?'flex':undefined}}>{bare?<ComboboxChipsInput aria-label='Fruit' data-testid='input'/>:<ComboboxInput aria-label='Fruit' data-testid='input'/>}</div>
   </div>
   <ComboboxContent anchor={anchor} data-testid='content'><ComboboxList>{(item:string)=><ComboboxItem key={item} value={item} disabled={item==='Banana'} data-testid={`item-${item}`}>{item}</ComboboxItem>}</ComboboxList></ComboboxContent>
  </Combobox>
 </main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
