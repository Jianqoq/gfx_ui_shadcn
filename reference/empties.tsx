import * as React from "react";
import {Empty,EmptyHeader,EmptyTitle,EmptyDescription,EmptyMedia,EmptyContent} from "./generated/components/empty";
import {Button} from "./generated/components/button";
import {Folder} from "lucide-react";
import cases from "../tests/fixtures/empty-cases.json";
const parts={empty:Empty,header:EmptyHeader,title:EmptyTitle,description:EmptyDescription,media:EmptyMedia,content:EmptyContent};
function Node({node,prefix,style}) {
 const {kind,id,children=[],text,height,width,variant}=node;
 const common={"data-testid":`${prefix}-${id}`,style:{...(height?{height}:{}),...(width?{width}:{})}};
 if(kind==="text")return <div {...common}>{text}</div>;
 // Explicit sizes are authored on both sides. Automatic descendant-SVG defaults are a separate gate.
 if(kind==="icon")return <Folder {...common} style={{width:style==="nova"?16:24,height:style==="nova"?16:24}}/>;
 if(kind==="image")return <div {...common} style={{...common.style,background:"#5096c8"}}/>;
 if(kind==="button")return <Button {...common} size="sm">{text}</Button>;
 const Part=parts[kind];
 return <Part {...common} {...(kind==="media"?{variant:variant||"default"}:{})}>{children.map(child=><Node key={child.id} node={child} prefix={prefix} style={style}/>)}</Part>;
}
export function Empties({style,theme}) {
 return <div style={{display:"flex",width:1040,minHeight:1000}}>{["light","dark"].map(mode=><section key={mode} className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",padding:24,background:"var(--background)",color:"var(--foreground)",fontSize:14,lineHeight:"20px",display:"flex",flexDirection:"column",gap:16}}>
 <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Empty states</h2>{cases.map(node=><Node key={node.id} node={node} prefix={mode} style={style}/>)}</section>)}</div>;
}
