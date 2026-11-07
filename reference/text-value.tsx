import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Input} from './generated/components/input';
import {Textarea} from './generated/components/textarea';
import './generated/reference.css';
const query=new URLSearchParams(location.search);
function Scene(){
 const [value,setValue]=React.useState('Initial');
 React.useLayoutEffect(()=>{(window as any).__setValue=setValue;});
 const Control=query.get('kind')==='textarea'?Textarea:Input;
 return <main className="style-nova"><Control data-testid="value" aria-label="Value" value={value}
  disabled={query.get('state')==='disabled'} readOnly={query.get('state')==='readonly'}
  onChange={event=>setValue(event.target.value)}/></main>;
}
createRoot(document.getElementById('root')!).render(<Scene/>);
