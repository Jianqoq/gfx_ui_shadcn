import * as React from "react";
import { Label } from "./generated/components/label";
import { Select, SelectContent, SelectGroup, SelectLabel, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select";
import cases from "../tests/fixtures/select-accessibility-cases.json";
const items = ["apple", "banana", "cherry"].map(value => ({value, label:value[0].toUpperCase()+value.slice(1)}));
export function SelectAccessibility({style, theme}) {
  const spec=cases.find(spec=>spec.name===new URLSearchParams(location.search).get("accessibility"));
  const [value,setValue]=React.useState(spec.value), [multiple,setMultiple]=React.useState(!!spec.multiple);
  const [open,setOpen]=React.useState(false), [details,setDetails]=React.useState(true), [fieldDisabled,setFieldDisabled]=React.useState(false);
  React.useEffect(()=>{
    const change=(event:Event)=>{
      const op=(event as CustomEvent<string>).detail;
      if(op==="open") setOpen(true);
      else if(op==="close") setOpen(false);
      else if(op==="activate") (document.querySelector('[data-testid="ax-trigger"]') as HTMLElement).click();
      else if(op==="mode") {setMultiple(!spec.multiple);setValue(spec.multiple?"banana":["banana"]);}
      else if(op==="detach") setDetails(false);
      else if(op==="field-update") setFieldDisabled(true);
      else throw new Error("Unknown accessibility operation "+op);
    };
    window.addEventListener("select-accessibility-change",change);
    return ()=>window.removeEventListener("select-accessibility-change",change);
  },[]);
  const disabled=!!spec.disabled||fieldDisabled, invalid=!!spec.invalid||fieldDisabled;
  return <main className={"style-"+style} style={{...theme("light"),width:1040,minHeight:480,padding:24,background:"var(--background)",color:"var(--foreground)"}}>
    <section style={{display:"flex",flexDirection:"column",alignItems:"flex-start",gap:8}}>
      <Label htmlFor="ax-control" id="ax-label" data-testid="ax-label">Fruit</Label>
      <Select value={value} multiple={multiple} open={open} onOpenChange={setOpen} onValueChange={setValue}
        items={items} itemToStringLabel={value=>items.find(item=>item.value===value)?.label??value}
        disabled={disabled} readOnly={!!spec.readOnly} required={!!spec.required}>
        <SelectTrigger id="ax-control" data-testid="ax-trigger" aria-describedby={details?"ax-description":undefined}
          aria-errormessage={details&&invalid?"ax-error":undefined} aria-invalid={invalid||undefined} style={{width:220}}>
          <SelectValue placeholder="Choose fruit" />
        </SelectTrigger>
        <SelectContent data-testid="ax-popup" alignItemWithTrigger={false}>
          <SelectGroup data-testid="ax-group"><SelectLabel data-testid="ax-group-label">Fruits</SelectLabel>
            {items.map(item=><SelectItem key={item.value} value={item.value} data-testid={"ax-"+item.value}>{item.label}</SelectItem>)}
          </SelectGroup>
        </SelectContent>
      </Select>
      {details&&<p id="ax-description" data-testid="ax-description" style={{fontSize:14,lineHeight:"20px"}}>Choose a fruit.</p>}
      {details&&invalid&&<p id="ax-error" data-testid="ax-error" style={{fontSize:14,lineHeight:"20px",color:"var(--destructive)"}}>A fruit is required.</p>}
      <output data-testid="ax-state" style={{display:"none"}}>{JSON.stringify({value,multiple,open,disabled,invalid})}</output>
    </section>
  </main>;
}
