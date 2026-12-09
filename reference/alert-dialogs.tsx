import * as React from "react";
import {AlertDialog,AlertDialogTrigger,AlertDialogContent,AlertDialogHeader,AlertDialogFooter,AlertDialogMedia,AlertDialogTitle,AlertDialogDescription,AlertDialogCancel,AlertDialogAction} from "./generated/components/alert-dialog";
import {Button} from "./generated/components/button";
import {Trash2} from "lucide-react";
export function AlertDialogs({style,theme}) {
 const p=new URLSearchParams(location.search),mode=p.get("mode")||"light",size=p.get("size")||"default",media=p.get("media")==="1",kind=p.get("kind")||"default";
 const [open,setOpen]=React.useState(false),[actions,setActions]=React.useState(0),[links,setLinks]=React.useState(0),events=React.useRef([]),complete=React.useRef([]);
 window.alertState={open,actions,links,events:events.current,complete:complete.current};
 React.useLayoutEffect(()=>{Object.entries(theme(mode)).forEach(([key,value])=>document.body.style.setProperty(key,value as string));document.body.className=`style-${style} ${mode==="dark"?"dark":""}`;document.body.style.background="var(--background)";},[mode,style]);
 return <main style={{width:"100vw",height:"100vh",padding:24,color:"var(--foreground)"}}>
 <AlertDialog {...(kind==="false-policy"?{modal:false,disablePointerDismissal:false}:{})} open={kind==="controlled"?false:open} onOpenChange={(value,details)=>{events.current.push({open:value,reason:details.reason});if(kind==="veto"&&!value)details.cancel();else if(kind!=="controlled")setOpen(value);}} onOpenChangeComplete={value=>complete.current.push(value)}>
 <AlertDialogTrigger data-testid="trigger" render={<Button variant="outline"/>}>Show alert dialog</AlertDialogTrigger>
 <AlertDialogContent size={size} data-testid="content">
  <AlertDialogHeader data-testid="header">{media&&<AlertDialogMedia data-testid="media"><Trash2 data-testid="icon"/></AlertDialogMedia>}
  <AlertDialogTitle data-testid="title">Are you absolutely sure?</AlertDialogTitle>
  <AlertDialogDescription data-testid="description">{kind==="rich"
    ? <>Read the <a href="#removal-policy" data-testid="policy" onClick={event=>{event.preventDefault();setLinks(count=>count+1);}}>removal policy</a> before you continue.</>
    : "This action cannot be undone. This will permanently delete your account and remove your data from our servers."}</AlertDialogDescription>
  </AlertDialogHeader>
  <AlertDialogFooter data-testid="footer"><AlertDialogCancel data-testid="cancel">Cancel</AlertDialogCancel><AlertDialogAction data-testid="action" onClick={()=>setActions(n=>n+1)}>Continue</AlertDialogAction></AlertDialogFooter>
 </AlertDialogContent></AlertDialog>
 </main>;
}
