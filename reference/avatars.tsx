import * as React from "react";
import {Avatar,AvatarImage,AvatarFallback,AvatarBadge,AvatarGroup,AvatarGroupCount} from "./generated/components/avatar";
import cases from "../tests/fixtures/avatar-cases.json";
const images={portrait:new URL("../assets/avatar-portrait.png",import.meta.url).href,wide:new URL("../assets/avatar-wide.png",import.meta.url).href,missing:"/avatar-missing.png"};
function Icon({id}) {return <svg data-testid={id} width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="2"><path d="M4 8h8M8 4v8"/></svg>}
function Node({node,mode}) {
 const id=suffix=>`${mode}-${node.id}${suffix?`-${suffix}`:""}`;
 const children=()=>node.children.map(child=><Node key={child.id} node={child} mode={mode}/>);
 const effects: React.CSSProperties = {
  transform: node.translate_x === undefined ? undefined : `translateX(${node.translate_x}px)`,
  filter: node.blur === undefined ? undefined : `blur(${node.blur}px)`,
  opacity: node.opacity,
 };
 if(node.kind==="row")return <div data-testid={id()} style={{...effects,display:"flex",width:node.width??56,height:node.height??32,overflow:node.clip?"hidden":undefined}}>{children()}</div>;
 if(node.kind==="group")return <AvatarGroup data-testid={id()} dir={node.direction} style={{width:node.width,marginRight:node.margin_right}}>{children()}</AvatarGroup>;
 if(node.kind==="wrapper")return <div data-testid={id()} data-size={node.data_size}>{children()}</div>;
 if(node.kind==="count")return <AvatarGroupCount data-testid={id()}>{node.icon?<Icon id={id("icon")}/>:node.text}</AvatarGroupCount>;
 return <Avatar size={node.size} data-testid={id()} style={{...effects,marginRight:node.margin_right,display:node.hidden?"none":undefined}}>
  {node.image&&<AvatarImage data-testid={id("image")} src={images[node.image]} alt="Profile picture"/>}
  <AvatarFallback data-testid={id("fallback")}>{node.fallback}</AvatarFallback>
  {node.badge&&<AvatarBadge data-testid={id("badge")}>{node.icon&&<Icon id={id("badge-icon")}/>}</AvatarBadge>}
 </Avatar>;
}
export function Avatars({style,theme}) {return <main style={{display:"flex",width:1040,minHeight:1080}}>{["light","dark"].map(mode=><section key={mode} className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:520,padding:24,background:"var(--background)",color:"var(--foreground)",display:"grid",gridTemplateColumns:"repeat(3,minmax(0,1fr))",gap:24,alignContent:"start"}}>{cases.map(node=><div key={node.id} style={{gridColumn:node.kind==="group"?"span 3":undefined,display:"flex",flexDirection:"column",alignItems:"flex-start",gap:8}}><div style={{fontSize:12,lineHeight:"16px"}}>{node.id}</div><Node node={node} mode={mode}/></div>)}</section>)}</main>}
