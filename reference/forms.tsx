import * as React from "react";
import {Input} from "./generated/components/input";
import {Button} from "./generated/components/button";
import {Select,SelectTrigger,SelectValue,SelectContent,SelectItem} from "./generated/components/select";
import {RadioGroup,RadioGroupItem} from "./generated/components/radio-group";
export function Forms({style,theme}){
 const variant=new URLSearchParams(location.search).get("form-variant")??"basic";
 const [fruit,setFruit]=React.useState(null),[account,setAccount]=React.useState(null);
 const events=React.useRef([]),[revision,refresh]=React.useState(0);
 React.useEffect(()=>{
  const change=event=>{
   if(event.detail==="fruit")setFruit("banana");
   else if(event.detail==="values"){setFruit("banana");setAccount("cash");}
   else if(event.detail==="reset")document.querySelector("form").reset();
   else if(event.detail==="submit")document.querySelector("form").requestSubmit();
   else throw new Error("Unknown mixed form operation "+event.detail);
  };
  window.addEventListener("mixed-form-change",change);return()=>window.removeEventListener("mixed-form-change",change);
 },[]);
 return <main className={"style-"+style} style={{...theme("light"),padding:24}}>
  <form id="mixed-owner" data-testid="mixed-owner" noValidate={variant==="no-validate"} style={{display:"flex",flexDirection:"column",gap:16,width:280}}
   onSubmit={event=>{event.preventDefault();events.current.push({kind:"submit",entries:Array.from(new FormData(event.currentTarget))});refresh(v=>v+1);}}
   onReset={event=>{if(variant==="cancel-reset")event.preventDefault();events.current.push({kind:"reset"});refresh(v=>v+1);}}>
   <Input name="note" defaultValue="" required aria-label="Note" data-testid="mixed-note"/>
   <Select name="fruit" value={fruit} onValueChange={setFruit} required items={[{value:"apple",label:"Apple"},{value:"banana",label:"Banana"}]}>
    <SelectTrigger data-testid="mixed-fruit" aria-label="Fruit" style={{width:280}}><SelectValue placeholder="Fruit"/></SelectTrigger>
    <SelectContent><SelectItem value="apple">Apple</SelectItem><SelectItem value="banana">Banana</SelectItem></SelectContent>
   </Select>
   <RadioGroup name="account" value={account} onValueChange={setAccount} required aria-label="Account" data-testid="mixed-account">
    <RadioGroupItem value="cash" aria-label="Cash" data-testid="mixed-cash"/>
    <RadioGroupItem value="margin" aria-label="Margin" data-testid="mixed-margin"/>
   </RadioGroup>
   <Button type={variant==="no-default"?"button":"submit"} disabled={variant==="disabled-default"} data-testid="mixed-submit">Submit</Button>
   <Button type="reset" data-testid="mixed-reset">Reset</Button>
  </form>
  <output data-testid="mixed-state" style={{display:"none"}}>{JSON.stringify({fruit,account,events:events.current,revision})}</output>
 </main>;
}
