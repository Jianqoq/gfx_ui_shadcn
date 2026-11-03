import {DirectionProvider} from "@base-ui/react/direction-provider";
import * as React from "react";
import {Tooltip,TooltipProvider,TooltipTrigger,TooltipContent} from "./generated/components/tooltip";
const parameters=new URLSearchParams(location.search);
const triggerStyle={width:100,height:32,fontSize:14,lineHeight:'20px',background:'var(--secondary)',color:'var(--foreground)',borderRadius:8,display:'flex',alignItems:'center',justifyContent:'center'} as const;
const sides=['top','bottom','left','right','inline-start','inline-end'] as const;
export function Tooltips({style,theme}) {
 const mode=parameters.get('mode')||'light', rtl=parameters.get('rtl')==='1', flow=parameters.get('flow')||'ltr', interactive=parameters.has('interactive');
 const border=Number(parameters.get('border')||0), popupStyle=border?{border:`${border}px solid transparent`}:undefined;
 const multi=parameters.has('multi');
 React.useLayoutEffect(()=>{Object.entries(theme(mode)).forEach(([key,value])=>document.body.style.setProperty(key,value as string));document.body.className=`style-${style} ${mode==='dark'?'dark':''}`;document.body.style.background='var(--background)';document.body.dir=flow;},[mode,style,flow]);
 const [events,setEvents]=React.useState<any[]>([]), [disabled,setDisabled]=React.useState(false);
 const [controlled,setControlled]=React.useState(false);
 const record=(name:string)=>(open:boolean,e:any)=>{setEvents(events=>[...events,{name,open,reason:e.reason}]);if(parameters.has('veto'))e.cancel();};
 React.useEffect(()=>{(window as any).tooltipState={events};},[events]);
 const content=(id:string)=><TooltipContent data-testid={id+'-popup'}><span data-testid={id+'-text'}>{id==='a'?'Tooltip A':id==='b'?'Tooltip B':id}</span></TooltipContent>;
 return <DirectionProvider direction={rtl?'rtl':'ltr'}><section dir={flow} className={`style-${style} ${mode==='dark'?'dark':''}`} style={{...theme(mode),position:'relative',width:640,minHeight:840,padding:24,background:'var(--background)',color:'var(--foreground)',fontSize:14,lineHeight:'20px'}}>
  {interactive?<TooltipProvider delay={Number(parameters.get('delay')||0)} closeDelay={Number(parameters.get('closeDelay')||0)} timeout={Number(parameters.get('timeout')||400)}>
   <div style={{display:'flex',gap:40,padding:120}}>
    <Tooltip disableHoverablePopup={parameters.has('noHover')} disabled={disabled} onOpenChange={record('a')} {...(parameters.has('controlled')?{open:controlled}:{})}><TooltipTrigger data-testid="a-trigger" style={triggerStyle} closeOnClick={!parameters.has('keepOnClick')}>Trigger A</TooltipTrigger>{content('a')}</Tooltip>
    <Tooltip disableHoverablePopup={parameters.has('noHover')} onOpenChange={record('b')}><TooltipTrigger data-testid="b-trigger" style={triggerStyle}>Trigger B</TooltipTrigger>{content('b')}</Tooltip>
   </div>
   <button data-testid="outside">Outside</button><button data-testid="disable" onClick={()=>setDisabled(v=>!v)}>Disable A</button><button data-testid="control" onClick={()=>setControlled(v=>!v)}>Set open</button>
  </TooltipProvider>:<>{sides.flatMap((side,i)=>['start','center','end'].map((align,j)=>{
   const id=side+'-'+align;
   return <div key={id} style={{position:'absolute',left:60+j*180,top:80+i*115}}><Tooltip defaultOpen><TooltipTrigger data-testid={id+'-trigger'} style={triggerStyle}>Trigger</TooltipTrigger><TooltipContent style={popupStyle} data-testid={id+'-popup'} side={side} align={align as any}>{multi?<><span data-testid={id+'-text-0'}>First</span><span data-testid={id+'-text-1'}>Second</span></>:<span data-testid={id+'-text'}>Tooltip</span>}</TooltipContent></Tooltip></div>;
  }))}</>}
 </section></DirectionProvider>;
}
