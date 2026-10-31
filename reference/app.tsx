import * as React from "react";
import { createRoot } from "react-dom/client";
import { THEMES } from "../upstream/themes";
import { Button } from "../upstream/base/button";
import { Badge } from "../upstream/base/badge";
import { Card, CardHeader, CardTitle, CardDescription, CardContent, CardFooter } from "../upstream/base/card";
import { Checkbox } from "../upstream/base/checkbox";
import { Switch } from "../upstream/base/switch";
import { Progress, ProgressLabel, ProgressValue } from "../upstream/base/progress";
import { Plus, Command } from "lucide-react";
import { Kbd, KbdGroup } from "../upstream/base/kbd";
import { AspectRatio } from "../upstream/base/aspect-ratio";
import { Skeleton } from "../upstream/base/skeleton";
import { Spinner } from "../upstream/base/spinner";
import { Input } from "../upstream/base/input";
import { Label } from "../upstream/base/label";
import { Textarea } from "../upstream/base/textarea";
import { Field, FieldLabel, FieldTitle, FieldDescription, FieldContent, FieldSet, FieldLegend, FieldGroup, FieldSeparator, FieldError } from "../upstream/base/field";
import "./generated/reference.css";
const vars = THEMES.find(t => t.name === "neutral")!.cssVars!;
function theme(mode="light") { return Object.fromEntries(Object.entries(vars[mode]).map(([k,v]) => [`--${k}`, v])); }
const parameters = new URLSearchParams(location.search);
const style = parameters.get("style") || "nova";
function Panel({ mode, prefix }) {
  const [value, setValue] = React.useState(42);
  return <section className={`style-${style} ${mode === "dark" ? "dark" : ""}`}
      style={{...theme(mode), width:"50%", padding:24, background:"var(--background)", color:"var(--foreground)", display:"flex", flexDirection:"column", gap:16}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Checkbox</h2>
    <div>{[
      ["Unchecked",false,false,false,false,false], ["Checked",true,false,false,false,false],
      ["Mixed",false,true,false,false,false], ["Read only",false,false,false,true,false],
      ["Disabled",true,false,true,false,false], ["Invalid",false,false,false,false,true],
      ["Disabled invalid",false,false,true,false,true],
    ].map(([name,checked,mixed,disabled,readOnly,invalid]) => <div key={name as string} style={{display:"flex",height:36,alignItems:"center",gap:12}}>
      <Checkbox data-testid={`${prefix}-checkbox-${name}`} aria-label={name as string} defaultChecked={!!checked} indeterminate={!!mixed} disabled={!!disabled} readOnly={!!readOnly} aria-invalid={!!invalid}/><span>{name}</span>
    </div>)}</div>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Switch</h2>
    <div>{[
      ["Notifications",false,"default",false,false], ["Enabled",true,"default",false,false],
      ["Small",true,"sm",false,false], ["Disabled",true,"default",true,false], ["Invalid",false,"default",false,true],
    ].map(([name,checked,size,disabled,invalid]) => <div key={name as string} style={{display:"flex",height:36,alignItems:"center",gap:12}}>
      <Switch data-testid={`${prefix}-switch-${name}`} aria-label={name as string} defaultChecked={!!checked} size={size as "default"|"sm"} disabled={!!disabled} aria-invalid={!!invalid}/><span>{name}</span>
    </div>)}</div>
    <Progress value={value} data-testid={`${prefix}-progress`}><ProgressLabel>Uploading</ProgressLabel><ProgressValue/></Progress>
    <Button data-testid={`${prefix}-complete`} onClick={()=>setValue(100)}>Complete upload</Button>
    <Button data-testid={`${prefix}-disabled-button`} disabled>Disabled button</Button>
  </section>;
}
function Foundation() {
  const [status,setStatus] = React.useState("Ready");
  return <main className={`style-${style}`} style={{...theme(),padding:32,display:"flex",flexDirection:"column",gap:24,color:"var(--foreground)"}}>
    <h1 style={{fontSize:24,lineHeight:"32px",fontWeight:600}}>shadcn/ui · Native Base components</h1>
    <p style={{color:"var(--muted-foreground)"}}>Nova · Neutral · Inter · Built directly on gfx_ui</p>
    <div style={{display:"flex",gap:12,alignItems:"center"}}>{["default","outline","secondary","ghost","destructive","link"].map(variant=><Button key={variant} variant={variant} onClick={()=>setStatus(`Activated ${variant[0].toUpperCase()+variant.slice(1)}`)}>{variant[0].toUpperCase()+variant.slice(1)}</Button>)}</div>
    <div style={{display:"flex",gap:12,alignItems:"center"}}>{[["xs","Extra small"],["sm","Small"],["default","Default size"],["lg","Large"]].map(([size,label])=><Button key={size} size={size}>{label}</Button>)}</div>
    <div style={{display:"flex",gap:12,alignItems:"center"}}>{["default","secondary","outline","destructive"].map(variant=><Badge key={variant} variant={variant}>{variant==="default" ? "Badge" : variant[0].toUpperCase()+variant.slice(1)}</Badge>)}</div>
    <Card style={{width:400}}><CardHeader><CardTitle>Scheduled reports</CardTitle><CardDescription>Weekly snapshots. No more manual exports.</CardDescription></CardHeader>
      <CardContent><p style={{fontSize:14,lineHeight:"24px",whiteSpace:"pre-line"}}>{"Choose a schedule.\nSend to channels or teammates.\nInclude charts, tables and key metrics."}</p></CardContent>
      <CardFooter><Button>Set up scheduled reports</Button></CardFooter></Card>
    <p>{status}</p>
  </main>;
}
function Buttons() {
  return <div style={{display:"flex",width:920,height:580}}>{["light","dark"].map(mode=><section key={mode} className={`style-${style} ${mode === "dark" ? "dark" : ""}`}
    style={{...theme(mode),width:"50%",padding:24,background:"var(--background)",color:"var(--foreground)",display:"flex",flexDirection:"column",alignItems:"flex-start",gap:12}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Button states</h2>
    {[
      ["Default",{}], ["Expanded outline",{variant:"outline","aria-expanded":true}],
      ["Expanded secondary",{variant:"secondary","aria-expanded":true}], ["Expanded ghost",{variant:"ghost","aria-expanded":true}],
      ["Invalid",{"aria-invalid":true}], ["Disabled invalid",{disabled:true,"aria-invalid":true}],
      ["Popup",{"aria-haspopup":"dialog"}], ["Link",{variant:"link"}],
      ["Add item",{}], ["Icon",{size:"icon-sm","aria-label":"Icon"}], ["Destructive",{variant:"destructive"}],
    ].map(([label,props])=><Button key={label} data-testid={`${mode}-button-${label}`} {...props}>
      {label === "Icon" ? <Plus/> : label === "Add item" ? <><Plus data-icon="inline-start"/>{label}</> : label}
    </Button>)}
  </section>)}</div>;
}
function LayoutParts() {
  return <div style={{display:"flex",width:920,height:640}}>{["light","dark"].map(mode=><section key={mode} className={`style-${style} ${mode === "dark" ? "dark" : ""}`}
    style={{...theme(mode),width:"50%",padding:24,background:"var(--background)",color:"var(--foreground)",display:"flex",flexDirection:"column",gap:16}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Keyboard hints</h2>
    <KbdGroup>{["Ctrl","Shift","K"].map(label=><Kbd key={label}>{label}</Kbd>)}</KbdGroup>
    <Kbd><Command/>K</Kbd>
    <div data-slot="tooltip-content" style={{width:200,height:36,padding:8,borderRadius:8,display:"flex",alignItems:"center",background:"var(--foreground)"}}><Kbd>Esc</Kbd></div>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Aspect ratio</h2>
    {[[16/9,320,"16 : 9"],[1,120,"1 : 1"]].map(([ratio,width,label])=><div key={label} style={{width}}><AspectRatio ratio={ratio}><div style={{width:"100%",height:"100%",display:"flex",alignItems:"center",justifyContent:"center",background:"var(--muted)",color:"var(--muted-foreground)"}}>{label}</div></AspectRatio></div>)}
  </section>)}</div>;
}
function Loading() {
  return <main style={{width:920,height:400,display:"flex",flexDirection:"column"}}><div style={{display:"flex",flexGrow:1,minHeight:0}}>{["light","dark"].map(mode=><section key={mode} className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",height:"100%",padding:24,display:"flex",flexDirection:"column",gap:16,background:"var(--background)",color:"var(--foreground)"}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Loading states</h2>
    <Skeleton style={{width:320,height:80}}/><Skeleton style={{width:280,height:16}}/><Skeleton style={{width:180,height:16}}/>
    <div style={{display:"flex",alignItems:"center",gap:8}}><Spinner/>Loading</div>
  </section>)}</div><div className={`style-${style}`} style={{...theme(),height:64,padding:16,display:"flex",gap:12}}><Button>Toggle visibility</Button><Button>Toggle motion</Button></div></main>;
}
function TextInputs() {
  return <div style={{display:"flex",width:920,height:640}}>{["light","dark"].map(mode=><section key={mode} className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",height:"100%",padding:24,display:"flex",flexDirection:"column",gap:16,background:"var(--background)",color:"var(--foreground)"}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Text inputs</h2>
    <Input data-testid={`${mode}-input-empty`} aria-label="Email" placeholder="Your email"/>
    <Input aria-label="Read only" value="Read only" readOnly/>
    <Input aria-label="Disabled" value="Disabled" disabled/>
    <Input aria-label="Invalid" value="Invalid" aria-invalid/>
    <Input data-testid={`${mode}-input-unicode`} aria-label="Unicode" defaultValue={"e\u0301👨‍👩‍👧‍👦"}/>
    <Textarea data-testid={`${mode}-textarea`} aria-label="Message" placeholder="Your message"/>
  </section>)}</div>;
}
function FeedbackPanel({ mode }) {
  const [visible,setVisible]=React.useState(true);
  return <section className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",height:"100%",padding:24,display:"flex",flexDirection:"column",gap:16,background:"var(--background)",color:"var(--foreground)"}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Field feedback</h2>
    <div role="group" style={{display:"flex",flexDirection:"column",gap:8}}>
      <Input data-testid={`${mode}-email`} aria-label="Email" defaultValue="Invalid email" aria-invalid={visible} aria-describedby={visible?`${mode}-feedback`:undefined} aria-errormessage={visible?`${mode}-feedback`:undefined}/>
      <FieldError id={`${mode}-feedback`} data-testid={`${mode}-feedback`} errors={visible?[{message:"Enter a valid email address."},{message:"Enter a valid email address."}]:[]}/>
    </div>
    <h3 style={{fontSize:14,lineHeight:"20px",fontWeight:500}}>Multiple messages</h3>
    <FieldError data-testid={`${mode}-multiple`} errors={[{message:"Use at least 8 characters."},{message:"Add a number or a symbol."},{message:"Use at least 8 characters."}]}/>
    <h3 style={{fontSize:14,lineHeight:"20px",fontWeight:500}}>Custom message</h3>
    <FieldError errors={[{message:"Ignored error"}]}>Please review your account details.</FieldError>
    <Button data-testid={`${mode}-toggle`} style={{alignSelf:"flex-start"}} onClick={()=>setVisible(!visible)}>Toggle feedback</Button>
  </section>;
}
function FieldFeedback() {return <div style={{display:"flex",width:920,height:420}}><FeedbackPanel mode="light"/><FeedbackPanel mode="dark"/></div>}
function FieldsPanel({ mode }) {
  const [disabled,setDisabled]=React.useState(false);
  return <section className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",height:"100%",padding:24,display:"flex",flexDirection:"column",gap:16,background:"var(--background)",color:"var(--foreground)"}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Account settings</h2>
    <FieldSet disabled={disabled} data-testid={`${mode}-set`}>
      <FieldLegend data-testid={`${mode}-legend`}>Profile</FieldLegend>
      <FieldDescription data-testid={`${mode}-legend-description`}>Choose how your account appears.</FieldDescription>
      <FieldGroup data-testid={`${mode}-group`}>
        <Field data-testid={`${mode}-email-field`} data-invalid="true" data-disabled={disabled}>
          <FieldLabel data-testid={`${mode}-email-label`} htmlFor={`${mode}-email-input`}>Email address</FieldLabel>
          <Input data-testid={`${mode}-email-input`} id={`${mode}-email-input`} aria-invalid="true" placeholder="name@example.com" aria-describedby={`${mode}-email-description ${mode}-email-error`}/>
          <FieldDescription id={`${mode}-email-description`} data-testid={`${mode}-email-description`}>Used for important account updates.</FieldDescription>
          <FieldError id={`${mode}-email-error`} data-testid={`${mode}-email-error`} errors={[{message:"Enter a valid email address."}]}/>
        </Field>
        <Field orientation="horizontal" data-testid={`${mode}-notification-field`} data-disabled={disabled}>
          <Checkbox id={`${mode}-notification`} data-testid={`${mode}-notification`} aria-label="Product updates"/>
          <FieldContent data-testid={`${mode}-notification-content`}>
            <FieldLabel data-testid={`${mode}-notification-label`} htmlFor={`${mode}-notification`}>Product updates</FieldLabel>
            <FieldDescription>Receive occasional product news.</FieldDescription>
          </FieldContent>
        </Field>
        <FieldSeparator data-testid={`${mode}-separator`}>Or continue with</FieldSeparator>
        <Field orientation="responsive" data-testid={`${mode}-responsive-field`} data-disabled={disabled}>
          <FieldLabel data-testid={`${mode}-timezone-label`} htmlFor={`${mode}-timezone`}>Timezone</FieldLabel>
          <Input id={`${mode}-timezone`} data-testid={`${mode}-timezone`} aria-label="Timezone" defaultValue="UTC" style={{width:260,flexShrink:0}}/>
        </Field>
        <FieldLabel data-testid={`${mode}-wrapped-label`} htmlFor={`${mode}-security`}>
          <Field orientation="horizontal" data-testid={`${mode}-wrapped-field`} data-disabled={disabled}>
            <Checkbox id={`${mode}-security`} data-testid={`${mode}-security`} aria-label="Security alerts" defaultChecked/>
            <FieldContent>
              <FieldTitle>Security alerts</FieldTitle>
              <FieldDescription>Keep account protection enabled.</FieldDescription>
            </FieldContent>
          </Field>
        </FieldLabel>
      </FieldGroup>
    </FieldSet>
    <Button data-testid={`${mode}-toggle-fields`} style={{alignSelf:"flex-start"}} onClick={()=>setDisabled(!disabled)}>Toggle disabled</Button>
  </section>;
}
function Fields() {return <div style={{display:"flex",width:"100%",height:860}}><FieldsPanel mode="light"/><FieldsPanel mode="dark"/></div>}
function LabelsPanel({mode}) {
  const [disabled,setDisabled]=React.useState(true);
  return <section className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",height:"100%",padding:24,display:"flex",flexDirection:"column",gap:20,background:"var(--background)",color:"var(--foreground)"}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Native labels</h2>
    <div style={{display:"flex",flexDirection:"column",gap:8}}>
      <Label htmlFor={`${mode}-label-input`} data-testid={`${mode}-email-label`}>Email address</Label>
      <Input id={`${mode}-label-input`} data-testid={`${mode}-input`} aria-label="Email" placeholder="name@example.com"/>
    </div>
    <div style={{display:"flex",alignItems:"center",gap:8}}>
      <Checkbox id={`${mode}-label-checkbox`} data-testid={`${mode}-checkbox`} aria-label="Product updates"/>
      <Label htmlFor={`${mode}-label-checkbox`} data-testid={`${mode}-checkbox-label`}>Product updates</Label>
    </div>
    <Label data-testid={`${mode}-wrapped-label`} aria-label="Weekly reports">
      <Checkbox data-testid={`${mode}-primary`} aria-label="Weekly reports"/>
      <Checkbox data-testid={`${mode}-secondary`} aria-label="Secondary option"/>
      Weekly reports
    </Label>
    <div style={{display:"flex",alignItems:"center",gap:8}}>
      <Input id={`${mode}-label-peer`} data-testid={`${mode}-peer`} className="peer" aria-label="Disabled peer" disabled={disabled} value="Disabled" readOnly style={{width:160,flexShrink:0}}/>
      <Label htmlFor={`${mode}-label-peer`} data-testid={`${mode}-peer-label`}>Disabled peer</Label>
    </div>
    <div className="group" data-disabled={disabled}><Label data-testid={`${mode}-group-label`}>Disabled group</Label></div>
    <Label data-testid={`${mode}-caption`}>Unassociated label</Label>
    <Button data-testid={`${mode}-toggle`} style={{alignSelf:"flex-start"}} onClick={()=>setDisabled(!disabled)}>Toggle disabled</Button>
  </section>;
}
function Labels() {return <div style={{display:"flex",width:920,height:520}}><LabelsPanel mode="light"/><LabelsPanel mode="dark"/></div>}
createRoot(document.getElementById("root")!).render(parameters.get("scene")==="labels" ? <Labels/> : parameters.get("scene")==="foundation" ? <Foundation/> : parameters.get("scene")==="buttons" ? <Buttons/> : parameters.get("scene")==="layout" ? <LayoutParts/> : parameters.get("scene")==="loading" ? <Loading/> : parameters.get("scene")==="inputs" ? <TextInputs/> : parameters.get("scene")==="field" ? <FieldFeedback/> : parameters.get("scene")==="fields" ? <Fields/> :
  <div style={{display:"flex",width:920,height:750}}><Panel prefix="light" mode="light"/><Panel prefix="dark" mode="dark"/></div>);
