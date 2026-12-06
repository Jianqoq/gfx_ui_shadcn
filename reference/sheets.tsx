import * as React from "react";
import {flushSync} from "react-dom";
import {Sheet,SheetTrigger,SheetClose,SheetContent,SheetHeader,SheetFooter,SheetTitle,SheetDescription} from "./generated/components/sheet";
import {Button} from "./generated/components/button";
import {Input} from "./generated/components/input";
export function Sheets({style,theme}) {
 const p=new URLSearchParams(location.search),mode=p.get("mode")||"light",[side,setSide]=React.useState(p.get("side")||"right"),[open,setOpen]=React.useState(false);
 const events=React.useRef([]);window.sheetEvents=events.current;
 if (p.get("motion")==="1") {
  window.setSheetOpen = value => flushSync(() => setOpen(value));
  window.setSheetSide = value => flushSync(() => setSide(value));
 }
 React.useLayoutEffect(()=>{Object.entries(theme(mode)).forEach(([key,value])=>document.documentElement.style.setProperty(key,value as string));document.documentElement.classList.toggle("dark",mode==="dark");document.body.style.background="var(--background)";},[mode]);
 return <main className={`style-${style}`} style={{...theme(mode),width:"100vw",height:"100vh",padding:24,color:"var(--foreground)",display:"flex",flexDirection:"column",alignItems:"flex-start",gap:16}}>
 <h1 style={{fontSize:20,lineHeight:"28px",fontWeight:600}} data-testid="heading">Sheet</h1>
 <Sheet open={open} onOpenChange={(value,details)=>{events.current.push({open:value,reason:details.reason});setOpen(value);}} onOpenChangeComplete={value=>{window.sheetComplete??=[];window.sheetComplete.push(value);}}>
 <SheetTrigger render={<Button variant="outline"/>} data-testid="trigger">Open sheet</SheetTrigger>
 <SheetContent side={side} data-testid="content">
  <SheetHeader data-testid="header"><SheetTitle data-testid="title">Edit profile</SheetTitle><SheetDescription data-testid="description">Make changes to your profile here.</SheetDescription></SheetHeader>
  <div data-testid="fields" style={{padding:16,display:"flex",flexDirection:"column",gap:8}}><label style={{lineHeight:"20px"}} htmlFor="sheet-name" data-testid="name-label">Name</label><Input id="sheet-name" data-testid="name" defaultValue="Ada Lovelace"/></div>
  <SheetFooter data-testid="footer"><SheetClose render={<Button/>} data-testid="save">Save changes</SheetClose><SheetClose render={<Button variant="outline"/>} data-testid="cancel">Cancel</SheetClose></SheetFooter>
 </SheetContent></Sheet>
 </main>;
}
