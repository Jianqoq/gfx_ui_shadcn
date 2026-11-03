import * as React from 'react';
import {InputGroupButton,InputGroupText} from './generated/components/input-group';
import {Plus} from 'lucide-react';
export function InputGroupParts({style,theme}) {
 const q=new URLSearchParams(location.search),mode=q.get('mode')??'light',size=q.get('size')??'xs',variant=q.get('variant')??'ghost';
 const [count,setCount]=React.useState(0);
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme(mode),width:400,height:180,padding:24,background:'var(--background)',color:'var(--foreground)',fontSize:32,lineHeight:'44px',fontWeight:500,display:'flex',flexDirection:'column',alignItems:'flex-start',gap:16}}>
  <InputGroupButton data-testid='action' size={size} variant={variant} aria-label='Send' onClick={()=>setCount(n=>n+1)}>{size.startsWith('icon-')?<Plus/>:'Send'}</InputGroupButton>
  <InputGroupText data-testid='note'><Plus data-testid='icon' aria-hidden='true'/><span data-testid='copy'>USD</span></InputGroupText>
  <output data-testid='count' style={{display:'none'}}>{count}</output>
 </main>;
}
