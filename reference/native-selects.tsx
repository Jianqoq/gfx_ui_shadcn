import * as React from "react";
import {NativeSelect,NativeSelectOption,NativeSelectOptGroup} from "./generated/components/native-select";
import cases from "../tests/fixtures/native-select-cases.json";
export function NativeSelects({style,theme}) {
 const query=new URLSearchParams(location.search),mode=query.get("mode")??"light";
 const spec=cases.find(c=>c.name===query.get("case"))??cases[0];
 const [value,setValue]=React.useState(spec.value);
 const events=React.useRef([]),output=React.useRef(null);
 const record=(kind,s)=>{events.current.push({kind,value:s.value,index:s.selectedIndex,values:Array.from(s.selectedOptions).map(o=>o.value)});if(output.current)output.current.textContent=JSON.stringify(events.current);};
 const option=node=><NativeSelectOption key={node.id} data-testid={node.id} value={node.value} label={node.label} disabled={node.disabled} hidden={node.hidden} selected={node.selected}>{node.text}</NativeSelectOption>;
 return <main className={"style-"+style+(mode==="dark"?" dark":"")} style={{...theme(mode),width:760,height:540,padding:24,background:"var(--background)",color:"var(--foreground)"}}>
  <form data-testid="form" onSubmit={e=>e.preventDefault()}>
   <NativeSelect aria-label="Fruit" data-testid="select" name="fruit" size={spec.size} dir={spec.dir} disabled={spec.disabled} multiple={spec.multiple} required={spec.required} aria-invalid={spec.invalid||undefined}
    value={spec.controlled?value:undefined} defaultValue={spec.defaultValue}
    onInput={e=>record("input",e.currentTarget)}
    onChange={e=>{const s=e.currentTarget;record("change",s);if(spec.controlled==="managed")setValue(spec.multiple?Array.from(s.selectedOptions).map(o=>o.value):s.value);}}>
    {spec.nodes.map(node=>node.options?<NativeSelectOptGroup key={node.id} data-testid={node.id} label={node.label} disabled={node.disabled}>{node.options.map(option)}</NativeSelectOptGroup>:option(node))}
   </NativeSelect>
  </form>
  <output ref={output} data-testid="events" style={{display:"none"}}>{JSON.stringify(events.current)}</output>
 </main>;
}
