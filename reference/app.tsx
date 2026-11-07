import {KbdComposition} from "./kbd-composition";
import {InputGroupParts} from "./input-group-parts";
import {InputGroups} from "./input-groups";
import {NativeSelects} from "./native-selects";
import {InlineDescriptions} from "./inline-descriptions";
import {Items} from "./items";
import {Selects} from "./selects";
import {Avatars} from "./avatars";
import {Tables} from "./tables";
import {HoverCards} from "./hover-cards";
import {Tooltips} from "./tooltips";
import {Bubbles} from "./bubbles";
import {TabsScene} from "./tabs";
import {Breadcrumbs} from "./breadcrumbs";
import {Popovers} from "./popovers";
import {Directions} from "./directions";
import {AlertDialogs} from "./alert-dialogs";
import {AlertProse} from "./alert-prose";
import {AlertLayout} from "./alert-layout";
import {Separators} from "./separators";
import {CardStructure} from "./card-structure";
import {Sheets} from "./sheets";
import {Collapsibles} from "./collapsibles";
import {Empties} from "./empties";
import {Cards} from "./cards";
import {Accordions} from "./accordions";
import {ProseLinks} from "./prose-links";
import {Dialogs} from "./dialogs";
import {RadioGroups} from "./radio-groups";
import {ButtonShadows} from "./button-shadows";
import {PaginationScene} from "./pagination";
import {DirectionProvider} from "@base-ui/react/direction-provider";
import {Toggle} from "./generated/components/toggle";
import {ToggleGroup,ToggleGroupItem} from "./generated/components/toggle-group";
import {Alert,AlertTitle,AlertDescription,AlertAction} from "./generated/components/alert";
import * as React from "react";
import { createRoot } from "react-dom/client";
import { THEMES } from "../upstream/themes";
import { Button } from "./generated/components/button";
import { ButtonGroup, ButtonGroupText, ButtonGroupSeparator } from "./generated/components/button-group";
import { Badge } from "./generated/components/badge";
import { Card, CardHeader, CardTitle, CardDescription, CardContent, CardFooter } from "./generated/components/card";
import { Checkbox } from "./generated/components/checkbox";
import { Switch } from "./generated/components/switch";
import { Progress, ProgressLabel, ProgressValue } from "./generated/components/progress";
import { Plus, Command } from "lucide-react";
import { Kbd, KbdGroup } from "./generated/components/kbd";
import { AspectRatio } from "./generated/components/aspect-ratio";
import { Skeleton } from "./generated/components/skeleton";
import { Spinner } from "./generated/components/spinner";
import { Input } from "./generated/components/input";
import { Label } from "./generated/components/label";
import { Textarea } from "./generated/components/textarea";
import { Field, FieldLabel, FieldTitle, FieldDescription, FieldContent, FieldSet, FieldLegend, FieldGroup, FieldSeparator, FieldError } from "./generated/components/field";
import { LoadingComposition } from "./loading-composition";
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
function GroupsPanel({mode}) {
  const [vertical,setVertical]=React.useState(false);
  return <section className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",padding:24,display:"flex",flexDirection:"column",alignItems:"flex-start",gap:16,background:"var(--background)",color:"var(--foreground)"}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Button groups</h2>
    <ButtonGroup data-testid={`${mode}-horizontal`}>{["Previous","Current","Next"].map(label=><Button key={label} variant="outline" data-testid={`${mode}-${label}`}>{label}</Button>)}</ButtonGroup>
    <ButtonGroup><Button size="xs" variant="outline" data-testid={`${mode}-solo`}>Single</Button></ButtonGroup>
    <ButtonGroup orientation="vertical" style={{width:180}} data-testid={`${mode}-vertical`}>{["First","Middle","Last"].map(label=><Button key={label} variant="outline" data-testid={`${mode}-${label}`}>{label}</Button>)}</ButtonGroup>
    <ButtonGroup><Button>Save</Button><ButtonGroupSeparator data-testid={`${mode}-separator`}/><Button size="icon" aria-label="More"><Plus/></Button></ButtonGroup>
    <ButtonGroup><Button>Save</Button><ButtonGroupSeparator className="w-px" data-testid={`${mode}-explicit-separator`}/><Button size="icon" aria-label="More explicit"><Plus/></Button></ButtonGroup>
    <ButtonGroup style={{width:400}}><ButtonGroupText data-testid={`${mode}-prefix`}>https://</ButtonGroupText><Input data-testid={`${mode}-input`} value="example.com" readOnly aria-label="URL"/><Button variant="outline">Go</Button></ButtonGroup>
    <ButtonGroup data-testid={`${mode}-nested`}><ButtonGroup><Button variant="outline">1</Button><Button variant="outline">2</Button></ButtonGroup><ButtonGroup><Button variant="outline">A</Button><Button variant="outline">B</Button></ButtonGroup></ButtonGroup>
    <ButtonGroup><span style={{alignSelf:"center",paddingRight:8}}>Page</span><Button variant="outline">1</Button><Button variant="outline">2</Button></ButtonGroup>
    <ButtonGroup orientation={vertical?"vertical":"horizontal"} data-testid={`${mode}-dynamic`}><Button variant="outline" onClick={()=>setVertical(!vertical)}>Orientation</Button><Button variant="outline" disabled>Disabled</Button><Button variant="outline">End</Button></ButtonGroup>
  </section>;
}
function Groups(){return <div style={{display:"flex",width:1040,height:720}}><GroupsPanel mode="light"/><GroupsPanel mode="dark"/></div>}

function AlertIcon({size}: {size?: React.CSSProperties} = {}){return <svg style={size} xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M12 9v4m0 4h.01M10.3 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.7 3.86a2 2 0 0 0-3.4 0Z"/></svg>}
function AlertsPanel({mode}){
  const [destructive,setDestructive]=React.useState(false);
  const [action,setAction]=React.useState(true);
  return <section className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",padding:24,background:"var(--background)",color:"var(--foreground)",display:"flex",flexDirection:"column",gap:16}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Alerts</h2>
    <Alert data-testid={`${mode}-alert-icon`}><AlertIcon size={destructive?{width:20,height:18}:undefined}/><AlertTitle>Scheduled report ready</AlertTitle><AlertDescription>Your report is ready to download.</AlertDescription></Alert>
    <Alert data-testid={`${mode}-alert-plain`}><AlertTitle>Connection restored</AlertTitle><AlertDescription>All updates are now synchronized.</AlertDescription></Alert>
    <Alert data-testid={`${mode}-alert-title`}><AlertTitle>Changes saved</AlertTitle></Alert>
    <Alert data-testid={`${mode}-alert-description`}><AlertDescription>All your changes have been saved.</AlertDescription></Alert>
    <Alert variant={destructive?"default":"destructive"} data-testid={`${mode}-alert-error`}><AlertIcon/><AlertTitle>Unable to save</AlertTitle><AlertDescription>Please check your connection and try again.</AlertDescription></Alert>
    <Alert data-testid={`${mode}-alert-action`}><AlertIcon/><AlertTitle>Item moved</AlertTitle><AlertDescription>You can restore the previous location.</AlertDescription>{action&&<AlertAction><Button size="xs" variant="outline" onClick={()=>setAction(false)} data-testid={`${mode}-alert-dismiss`}>Undo</Button></AlertAction>}</Alert>
    <Alert data-testid={`${mode}-alert-wrap`}><AlertIcon/><AlertTitle>Check your configuration</AlertTitle><AlertDescription>The selected history range includes dates without data. Review the configuration before starting a new replay.</AlertDescription></Alert>
    <Button style={{alignSelf:"flex-start"}} onClick={()=>setDestructive(!destructive)} data-testid={`${mode}-alert-toggle`}>Toggle variant</Button>
  </section>;
}
function Alerts(){return <div style={{display:"flex",width:1040,height:740}}><AlertsPanel mode="light"/><AlertsPanel mode="dark"/></div>}

function ToggleIcon({marker}){return <svg data-icon={marker} xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M6 4h8a4 4 0 0 1 0 8H6m0 0h9a4 4 0 0 1 0 8H6V4"/></svg>}
function TogglesPanel({mode}){
  const [status,setStatus]=React.useState("Ready");
  const [generation,setGeneration]=React.useState(0);
  return <section className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",padding:24,background:"var(--background)",color:"var(--foreground)",display:"flex",flexDirection:"column",alignItems:"flex-start",gap:12}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Toggle</h2>
    {[["Default",{}],["Pressed",{defaultPressed:true}],["Outline",{variant:"outline"}],["Outline pressed",{variant:"outline",defaultPressed:true}],["Disabled",{disabled:true}],["Disabled pressed",{disabled:true,defaultPressed:true}],["Invalid",{"aria-invalid":true}],["Invalid outline",{"aria-invalid":true,variant:"outline"}],["Small",{size:"sm"}],["Large",{size:"lg"}]].map(([label,props])=><Toggle key={label} {...props} data-testid={`${mode}-toggle-${label}`}>{label}</Toggle>)}
    <div style={{display:"flex",gap:12,alignItems:"center"}}><Toggle aria-label="Bold" data-testid={`${mode}-toggle-icon`} onPressedChange={next=>setStatus(next?"Bold on":"Bold off")}><ToggleIcon/></Toggle><Toggle data-testid={`${mode}-toggle-leading`}><ToggleIcon marker="inline-start"/>Bold text</Toggle><Toggle data-testid={`${mode}-toggle-trailing`} size="sm">Bold text<ToggleIcon marker="inline-end"/></Toggle></div>
    <Toggle data-testid={`${mode}-toggle-custom`} data-generation={generation}><span data-testid={`${mode}-toggle-custom-child`} onClick={event=>{event.stopPropagation();setStatus("Custom clicked")}}>Custom content</span></Toggle>
    <Button data-testid={`${mode}-toggle-reconfigure`} onClick={()=>{setGeneration(g=>g+1);setStatus("Ready")}}>Reconfigure</Button>
    <Toggle variant="outline" data-testid={`${mode}-toggle-cancel`} onPressedChange={(_,details)=>{details.cancel();setStatus("Canceled")}}>Cancel change</Toggle>
    <div data-testid={`${mode}-toggle-status`}>{status}</div>
    {parameters.has("groups")&&<ToggleGroup data-testid={`${mode}-group-single`} defaultValue={["b"]} spacing={0} variant="outline"><ToggleGroupItem value="a">A</ToggleGroupItem><ToggleGroupItem value="b">B</ToggleGroupItem><ToggleGroupItem value="disabled" disabled>Disabled</ToggleGroupItem><ToggleGroupItem value="c">C</ToggleGroupItem></ToggleGroup>}
  </section>;
}
function Toggles(){return <div style={{display:"flex",width:1040,height:840}}><TogglesPanel mode="light"/><TogglesPanel mode="dark"/></div>}

function ToggleGroupsPanel({mode}){
  const [status,setStatus]=React.useState("Ready");const [single,setSingle]=React.useState(["b"]);const [multi,setMulti]=React.useState(["a"]);const [controlled,setControlled]=React.useState([]);
  const [disabledA,setDisabledA]=React.useState(false);const [hiddenB,setHiddenB]=React.useState(false);const [order,setOrder]=React.useState(["a","b","disabled","c"]);
  const section=(label,content)=><div style={{display:"flex",flexDirection:"column",gap:6,alignItems:"flex-start"}}><div>{label}</div>{content}</div>;
  return <section className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",padding:24,background:"var(--background)",color:"var(--foreground)",display:"flex",flexDirection:"column",alignItems:"flex-start",gap:12}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>ToggleGroup</h2>
    <Button data-testid={`${mode}-before`}>Before group</Button>
    {section("Single · joined outline",<ToggleGroup aria-label="Single" value={single} onValueChange={setSingle} variant="outline" spacing={0} data-testid={`${mode}-single`}>{order.map(v=><ToggleGroupItem key={v} value={v} data-testid={`${mode}-single-${v}`} disabled={v==="disabled" || (v==="a" && disabledA)} style={v==="b" && hiddenB?{display:"none"}:undefined}>{v==="disabled"?"Disabled":v.toUpperCase()}</ToggleGroupItem>)}</ToggleGroup>)}
    {section("Multiple · 8px gap",<ToggleGroup aria-label="Multiple" multiple value={multi} onValueChange={setMulti} data-testid={`${mode}-multiple`}>{["a","b","c"].map(v=><ToggleGroupItem key={v} value={v} data-testid={`${mode}-multiple-${v}`}>{v.toUpperCase()}</ToggleGroupItem>)}</ToggleGroup>)}
    {section("Vertical · small",<ToggleGroup aria-label="Vertical" orientation="vertical" variant="outline" size="sm" spacing={0} defaultValue={["buy"]} data-testid={`${mode}-vertical`}>{["Buy","Sell","Longer label"].map(v=><ToggleGroupItem key={v} size="lg" value={v.toLowerCase()} data-testid={`${mode}-vertical-${v}`}>{v}</ToggleGroupItem>)}</ToggleGroup>)}
    {section("RTL",<DirectionProvider direction="rtl"><ToggleGroup dir="rtl" aria-label="RTL" variant="outline" spacing={0} defaultValue={["b"]} data-testid={`${mode}-rtl`}>{["a","b","c"].map(v=><ToggleGroupItem key={v} value={v} data-testid={`${mode}-rtl-${v}`}>{v.toUpperCase()}</ToggleGroupItem>)}</ToggleGroup></DirectionProvider>)}
    {section("Cancellation",<ToggleGroup aria-label="Cancellation" variant="outline" onValueChange={(_,details)=>{details.cancel();setStatus("Group veto")}}><ToggleGroupItem value="item" data-testid={`${mode}-veto-item`} onPressedChange={(_,details)=>{details.cancel();setStatus("Item veto")}}>Item veto</ToggleGroupItem><ToggleGroupItem value="group" data-testid={`${mode}-veto-group`}>Group veto</ToggleGroupItem></ToggleGroup>)}
    {section("Controlled publication",<ToggleGroup aria-label="Controlled" variant="outline" value={controlled} onValueChange={()=>{setControlled(["b"]);setStatus("Controlled B")}}><ToggleGroupItem value="a" data-testid={`${mode}-controlled-a`}>A</ToggleGroupItem><ToggleGroupItem value="b" data-testid={`${mode}-controlled-b`}>B</ToggleGroupItem></ToggleGroup>)}
    <div style={{display:"flex",gap:8}}><Button data-testid={`${mode}-disable-a`} onClick={()=>setDisabledA(true)}>Disable A</Button><Button data-testid={`${mode}-hide-b`} onClick={()=>setHiddenB(true)}>Hide B</Button><Button data-testid={`${mode}-reverse`} onClick={()=>setOrder(["c","a","b","disabled"])}>Reorder</Button><Button data-testid={`${mode}-reset`} onClick={()=>{setDisabledA(false);setHiddenB(false);setSingle(["b"]);setStatus("Ready")}}>Reset</Button></div>
    <div data-testid={`${mode}-group-status`}>{status}</div>
  </section>;
}
function ToggleGroups(){return <div style={{display:"flex",width:1040,height:900}}><ToggleGroupsPanel mode="light"/><ToggleGroupsPanel mode="dark"/></div>}
const scenes: Record<string, () => React.ReactNode> = {
  "input-group-parts": () => <InputGroupParts style={style} theme={theme}/>,
  "input-groups": () => <InputGroups style={style} theme={theme}/>,
  "native-selects": () => <NativeSelects style={style} theme={theme}/>,
  "inline-descriptions": () => <InlineDescriptions style={style} theme={theme}/>,
  items: () => <Items style={style} theme={theme}/>,
  selects: () => <Selects style={style} theme={theme}/>,
  avatars: () => <Avatars style={style} theme={theme}/>,
  tables: () => <Tables style={style} theme={theme}/>,
  "hover-cards": () => <HoverCards style={style} theme={theme}/>,
  "tooltips": () => <Tooltips style={style} theme={theme}/>,
  "bubbles": () => <Bubbles style={style} theme={theme}/>,
  "tabs": () => <TabsScene style={style} theme={theme}/>,
  "breadcrumbs": () => <Breadcrumbs style={style} theme={theme}/>,
  "popovers": () => <Popovers style={style} theme={theme}/>,
  "directions": () => <Directions style={style} theme={theme}/>,
  "alert-dialogs": () => <AlertDialogs style={style} theme={theme}/>,
  "sheets": () => <Sheets style={style} theme={theme}/>,
  "collapsibles": () => <Collapsibles style={style} theme={theme}/>,
  "empties": () => <Empties style={style} theme={theme}/>,
  "cards": () => <Cards style={style} theme={theme}/>,
  "prose-links": () => <ProseLinks style={style} theme={theme}/>,
  "accordions": () => <Accordions style={style} theme={theme}/>,
  "dialogs": () => <Dialogs style={style} theme={theme}/>,
  "radio-groups": () => <RadioGroups style={style} theme={theme}/>,
  "button-shadows": () => <ButtonShadows style={style} theme={theme}/>,
  "pagination": () => <PaginationScene style={style} theme={theme}/>,
  "toggle-groups": () => <ToggleGroups/>,
  "toggles": () => <Toggles/>,
  "alerts": () => <Alerts/>,
  "alert-prose": () => <AlertProse style={style} theme={theme}/>,
  "alert-layout": () => <AlertLayout style={style} theme={theme}/>,
  separators: () => <Separators style={style} theme={theme}/>,
  "card-structure": () => <CardStructure style={style} theme={theme}/>,
  "groups": () => <Groups/>,
  "labels": () => <Labels/>,
  "foundation": () => <Foundation/>,
  "buttons": () => <Buttons/>,
  "layout": () => <LayoutParts/>,
  "loading": () => <Loading/>,
  "loading-composition": () => {
    const mode = parameters.get("mode") || "light";
    return <LoadingComposition style={style} mode={mode} tokens={theme(mode)}/>;
  },
  "kbd-composition": () => {const mode=parameters.get("mode") || "light"; return <KbdComposition style={style} mode={mode} tokens={theme(mode)}/>;},
  "inputs": () => <TextInputs/>,
  "field": () => <FieldFeedback/>,
  "fields": () => <Fields/>,
};
const renderScene = scenes[parameters.get("scene") || ""] ?? (() => <div style={{display:"flex",width:920,height:750}}><Panel prefix="light" mode="light"/><Panel prefix="dark" mode="dark"/></div>);
createRoot(document.getElementById("root")!).render(renderScene());
