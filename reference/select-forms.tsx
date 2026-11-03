import * as React from "react";
import {Select,SelectTrigger,SelectValue,SelectContent,SelectItem} from "./generated/components/select";
import cases from "../tests/fixtures/select-form-cases.json";
export function SelectForms({style,theme}) {
  const spec=cases.find(spec=>spec.name===new URLSearchParams(location.search).get("form"));
  const [value,setValue]=React.useState(spec.value);
  const options=spec.object?[spec.value,{id:"beta",title:"Object beta"}]:["apple","banana","cherry",""];
  const label=value=>spec.emptyLabel?"":spec.object?value.title:(value===""?"Empty choice":value[0].toUpperCase()+value.slice(1)+" display");
  React.useEffect(()=>{
    const action=event=>{
      if(event.detail==="change")setValue(spec.object?{id:"beta",title:"Object beta"}:spec.multiple?["banana","apple"]:"banana");
      else if(event.detail==="reset")document.querySelector("form").reset();
      else throw new Error("Unknown form operation "+event.detail);
    };
    window.addEventListener("select-form-change",action);
    return()=>window.removeEventListener("select-form-change",action);
  },[]);
  return <main className={"style-"+style} style={{...theme("light"),padding:24}}>
    <form data-testid="form-owner" onSubmit={event=>event.preventDefault()}>
      <Select value={value} onValueChange={setValue} multiple={!!spec.multiple}
        name={spec.fieldName??"fruit"} required={!!spec.required} disabled={!!spec.disabled} readOnly={!!spec.readOnly}
        itemToStringLabel={label} itemToStringValue={spec.object?(value=>value.id):spec.customWire?(value=>"wire:"+value):undefined}
        items={options.map(value=>({value,label:label(value)}))}>
        <SelectTrigger data-testid="form-trigger" aria-label="Fruit" style={{width:220}}><SelectValue placeholder="Choose fruit"/></SelectTrigger>
        <SelectContent>{options.map(value=><SelectItem key={spec.object?value.id:value} value={value}>{label(value)}</SelectItem>)}</SelectContent>
      </Select>
      <output data-testid="form-state" style={{display:"none"}}>{JSON.stringify(value)}</output>
    </form>
  </main>;
}
