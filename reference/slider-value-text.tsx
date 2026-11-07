import * as React from 'react';
import {createRoot} from 'react-dom/client';
import {Slider} from './generated/components/slider';
import {THEMES} from '../upstream/themes';
import cases from '../tests/fixtures/slider-value-text-cases.json';
import './generated/reference.css';

const query=new URLSearchParams(location.search),style=query.get('style')??'nova',mode=query.get('mode')??'light';
const spec=cases.find(item=>item.name===query.get('case'))! as any;
const vars=THEMES.find(theme=>theme.name==='neutral')!.cssVars![mode];
const theme=Object.fromEntries(Object.entries(vars).map(([name,value])=>[`--${name}`,value]));
const originalValue=()=>{
 const value=structuredClone(spec.value);
 if(spec.negativeZero)return -0;
 if(spec.negativeZeroFirst)value[0]=-0;
 return value;
};
function Scene(){
 const [value,setValue]=React.useState(originalValue),[locale,setLocale]=React.useState(spec.locale);
 const [format,setFormat]=React.useState(spec.format),events=React.useRef<any[]>([]);
 React.useEffect(()=>{
  (window as any).__sliderFormatAction=(action:string)=>{
   if(action==='locale')setLocale(locale==='de-DE'?'ar-EG':'de-DE');
   else if(action==='format')setFormat({style:'currency',currency:'USD',currencyDisplay:'code'});
   else if(action==='clear'){setFormat(undefined);setLocale(spec.locale);}
   else if(action==='values')setValue(current=>Array.isArray(current)?current.map(item=>item+0.25):current+0.25);
   else throw new Error('Unknown source action');
  };
  const bits=(number:number)=>{const data=new DataView(new ArrayBuffer(8));data.setFloat64(0,number);return data.getBigUint64(0).toString(16).padStart(16,'0');};
  (window as any).__sliderFormatState=()=>({
   value, value_bits:(Array.isArray(value)?value:[value]).map(bits),
   locale:locale??null,format:format??null,
   events:events.current,
  });
 });
 const vertical=spec.orientation==='vertical';
 return <main className={`style-${style}${mode==='dark'?' dark':''}`} style={{...theme,width:600,height:240,background:'var(--background)',color:'var(--foreground)'}}>
  <form data-testid="form"><Slider value={value} min={spec.min??0} max={spec.max??100} step={spec.step??0.001}
   disabled={!!spec.disabled} locale={locale} format={format} name="allocation"
   orientation={vertical?'vertical':'horizontal'} data-testid="slider"
   style={{position:'absolute',left:32,top:48,width:vertical?32:320,height:vertical?128:undefined}}
   onValueChange={(next,details)=>events.current.push({value:next,reason:details.reason})}/></form>
 </main>;
}
class Boundary extends React.Component<React.PropsWithChildren,{error:Error|null}>{
 state={error:null as Error|null};
 static getDerivedStateFromError(error:Error){return {error};}
 render(){return this.state.error?<output data-testid="source-error" data-name={this.state.error.name}>{this.state.error.message}</output>:this.props.children;}
}
createRoot(document.getElementById('root')!,{
 onCaughtError:(error)=>{if(!spec.error&&!spec.phase_error)console.error(error);},
}).render(<Boundary><Scene/></Boundary>);
