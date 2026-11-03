import * as React from "react";
import {InputGroup,InputGroupAddon,InputGroupButton,InputGroupInput,InputGroupTextarea,InputGroupText} from "./generated/components/input-group";
import {Input} from "./generated/components/input";
import {Textarea} from "./generated/components/textarea";
import {Plus} from "lucide-react";
import cases from "../tests/fixtures/input-group-cases.json";
export function InputGroups({style,theme}) {
 const query=new URLSearchParams(location.search),mode=query.get("mode")??"light";
 const spec=cases.find(c=>c.name===query.get("case"))??cases[0];
 const [clicks,setClicks]=React.useState(0),[addonClicks,setAddonClicks]=React.useState(0);
 return <main className={"style-"+style+(mode==="dark"?" dark":"")} style={{...theme(mode),width:760,height:540,padding:24,background:"var(--background)",color:"var(--foreground)"}}>
  <InputGroup data-testid="group" aria-label="Example group" style={{width:spec.width}}>
   {spec.children.map(part=>{
    if(part.type==="addon")return <InputGroupAddon key={part.id} data-testid={part.id} align={part.align} {...(part.override?{onClick:()=>setAddonClicks(n=>n+1)}:{})}>
     {part.button?<InputGroupButton data-testid="action" size={part.size??"xs"} disabled={part.disabled} aria-label="Send" onClick={()=>setClicks(n=>n+1)}>{part.size?.startsWith("icon-")?<Plus/>:part.nested?<span data-testid="button-label">Send</span>:"Send"}</InputGroupButton>:<InputGroupText>{part.text}</InputGroupText>}
    </InputGroupAddon>;
    const Component=part.type==="textarea"?(part.raw?Textarea:InputGroupTextarea):(part.raw?Input:InputGroupInput);
    return <Component key={part.id} data-testid={part.id} aria-label={part.id} defaultValue={part.value??""} placeholder="Enter a value" disabled={part.disabled} readOnly={part.readOnly} aria-invalid={part.invalid}/>;
   })}
  </InputGroup>
  <button data-testid="outside" style={{position:"absolute",left:600,top:400,width:40,height:24}}>Next</button>
  <output data-testid="counts" style={{display:"none"}}>{JSON.stringify({clicks,addonClicks})}</output>
 </main>;
}
