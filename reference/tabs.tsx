import * as React from "react";
import {Tabs,TabsList,TabsTrigger,TabsContent} from "./generated/components/tabs";
import {DirectionProvider} from "./generated/components/direction";
import {Button} from "./generated/components/button";
export function TabsScene({style,theme}) {
 const p=new URLSearchParams(location.search),mode=p.get("mode")||"light",vertical=p.get("orientation")==="vertical",kind=p.get("kind")||"manual",rtl=p.get("rtl")==="1";
 const [disabled,setDisabled]=React.useState(false),[removed,setRemoved]=React.useState(false),events=React.useRef([]);
 React.useLayoutEffect(()=>{Object.entries(theme(mode)).forEach(([k,v])=>document.body.style.setProperty(k,v as string));document.body.className=`style-${style} ${mode==="dark"?"dark":""}`;document.body.style.background="var(--background)";},[style,mode]);
 window.tabsState={events:events.current};
 const rootProps=kind==="controlled"?{value:"account"}:(kind==="implicit"||kind==="all-disabled")?{}:{defaultValue:kind==="explicit-disabled"?"locked":kind==="null"?null:"account"};
 const group=(name,variant)=><Tabs key={name} {...rootProps} orientation={vertical?"vertical":"horizontal"} data-testid={`${name}-root`} dir={rtl?"rtl":"ltr"} style={{width:520}} onValueChange={(value,details)=>{events.current.push({name,value,reason:details.reason,direction:details.activationDirection});if(kind==="veto")details.cancel();}}>
  <TabsList variant={variant} activateOnFocus={kind==="auto"} data-testid={`${name}-list`} aria-label={name}>
   {[['account','Account',disabled],['password','Password',false],['locked','Disabled',true],['billing','Billing',false]].filter(([key])=>key!=="password"||!removed).map(([key,label,off])=><TabsTrigger key={key as string} value={key} disabled={kind==="all-disabled"||!!off} data-testid={`${name}-${key}`}>{label}</TabsTrigger>)}
  </TabsList>
  {['account','password','locked','billing'].map(key=><TabsContent key={key} value={key} data-testid={`${name}-panel-${key}`}><div style={{display:"flex",flexDirection:"column",gap:8}}><p>{key[0].toUpperCase()+key.slice(1)} details.</p><Button data-testid={`${name}-action-${key}`} style={{alignSelf:"flex-start"}}>Continue</Button></div></TabsContent>)}
 </Tabs>;
 return <DirectionProvider direction={rtl?"rtl":"ltr"}><main style={{width:640,height:520,padding:24,display:"flex",flexDirection:"column",gap:24,color:"var(--foreground)",fontSize:14,lineHeight:"20px"}}>
  <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Tabs</h2>{group('default','default')}{group('line','line')}
  <div style={{display:"flex",gap:8}}><Button data-testid="disable" onClick={()=>setDisabled(!disabled)}>Toggle availability</Button><Button data-testid="remove" onClick={()=>setRemoved(true)}>Remove Password</Button></div>
 </main></DirectionProvider>;
}
