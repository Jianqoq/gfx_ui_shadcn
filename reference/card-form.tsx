import * as React from "react";
import {createRoot} from "react-dom/client";
import {Card,CardHeader,CardTitle,CardDescription,CardAction,CardContent,CardFooter} from "./generated/components/card";
import {Button} from "./generated/components/button";
import {Input} from "./generated/components/input";
import {Checkbox} from "./generated/components/checkbox";
import {Switch} from "./generated/components/switch";
import {Label} from "./generated/components/label";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";
const q=new URLSearchParams(location.search), initialStyle=q.get("style")??"nova", initialMode=q.get("mode")??"light";
function Scene() {
 const style=initialStyle;const [mode,setMode]=React.useState(initialMode);
 const [size,setSize]=React.useState<"default"|"sm">("default"),[name,setName]=React.useState("");
 const [privateProject,setPrivate]=React.useState(false),[notifications,setNotifications]=React.useState(false),[saves,setSaves]=React.useState(0);
 const vars=THEMES.find(t=>t.name==="neutral")!.cssVars![mode];
 const theme=Object.fromEntries(Object.entries(vars).map(([key,value])=>[`--${key}`,value]));
 const data={name,private:privateProject,notifications,saves,size,style,mode};
 return <main className={`style-${style}${mode==="dark"?" dark":""} flex flex-col gap-4`}
  style={{...theme,width:560,height:520,padding:24,background:"var(--background)",color:"var(--foreground)"}}>
  <div className="flex gap-2">
   <Button data-testid="mode" size="sm" variant="outline" onClick={()=>setMode(mode==="light"?"dark":"light")}>Theme</Button>
   <Button data-testid="size" size="sm" variant="outline" onClick={()=>setSize(size==="default"?"sm":"default")}>Size</Button>
  </div>
  <Card data-testid="card" size={size}>
   <CardHeader data-testid="header">
    <CardTitle data-testid="title">Project preferences</CardTitle>
    <CardDescription data-testid="description">Choose how this project is shared.</CardDescription>
    <CardAction data-testid="action"><Button data-testid="reset" size="xs" variant="ghost" onClick={()=>{
     setName("");setPrivate(false);setNotifications(false);setSaves(0);
    }}>Reset</Button></CardAction>
   </CardHeader>
   <CardContent data-testid="content"><div className="flex flex-col gap-4">
    <div className="flex flex-col gap-2">
     <Label data-testid="name-label" htmlFor="project-name">Project name</Label>
     <Input id="project-name" data-testid="name" placeholder="Project name" value={name} onChange={event=>setName(event.target.value)}/>
    </div>
    <div className="flex items-center gap-2">
     <Checkbox data-testid="private" id="private" checked={privateProject} onCheckedChange={setPrivate}/>
     <Label data-testid="private-label" htmlFor="private">Keep project private</Label>
    </div>
    <div className="flex items-center gap-2">
     <Switch data-testid="notifications" id="notifications" checked={notifications} onCheckedChange={setNotifications}/>
     <Label data-testid="notifications-label" htmlFor="notifications">Email notifications</Label>
    </div>
   </div></CardContent>
   <CardFooter data-testid="footer" className="justify-between gap-4 border-t">
    <span>{saves} saves</span>
    <Button data-testid="save" disabled={!name.trim()} onClick={()=>setSaves(saves+1)}>Save changes</Button>
   </CardFooter>
  </Card>
  <output hidden data-testid="data">{JSON.stringify(data)}</output>
 </main>;
}
createRoot(document.getElementById("root")!).render(<Scene/>);
