import * as React from "react";
import {Card,CardHeader,CardTitle,CardDescription,CardAction,CardContent,CardFooter} from "./generated/components/card";
import {Button} from "./generated/components/button";
import cases from "../tests/fixtures/card-cases.json";
const parts={card:Card,header:CardHeader,title:CardTitle,description:CardDescription,action:CardAction,content:CardContent,footer:CardFooter};
const image="data:image/svg+xml,"+encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="472" height="40"><rect width="472" height="40" fill="#5096c8"/></svg>');
function Node({node,prefix}) {
 const {kind,id,children=[],text,size,spacing,border,hidden,height,width,slot,dataSize}=node;
 const common = {
   "data-testid": `${prefix}-${id}`,
   style: {
     ...(hidden ? { display: "none" } : {}),
     ...(height !== undefined ? { height } : {}),
     ...(width !== undefined ? { width } : {}),
     ...(spacing !== undefined ? { "--card-spacing": `${spacing}px` } : {}),
   },
 };
 if(kind==="text")return <div {...common} style={{...common.style,whiteSpace:"pre-line"}}>{text}</div>;
 if(kind==="image")return <img {...common} alt="" src={image} style={{...common.style,width:"100%"}}/>;
 if(kind==="button")return <Button {...common} size="sm">{text}</Button>;
 const Part=parts[kind]||"div";
 return (
   <Part
     {...common}
     size={size}
     {...(slot !== undefined ? { "data-slot": slot } : {})}
     {...(dataSize !== undefined ? { "data-size": dataSize } : {})}
     className={border ? (kind === "header" ? "border-b" : "border-t") : undefined}
   >
     {children.map(child => <Node key={child.id} node={child} prefix={prefix} />)}
   </Part>
 );
}
export function Cards({style,theme}) {
 const group=new URLSearchParams(location.search).get("group")||"composition";
 return <div style={{display:"flex",width:1040,minHeight:1000}}>{["light","dark"].map(mode=><section key={mode} className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",padding:24,background:"var(--background)",color:"var(--foreground)",fontSize:14,lineHeight:"20px",display:"flex",flexDirection:"column",gap:24}}><h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Card · {group}</h2>{cases[group].map(node=><Node key={node.id} node={node} prefix={mode}/>)}</section>)}</div>;
}
