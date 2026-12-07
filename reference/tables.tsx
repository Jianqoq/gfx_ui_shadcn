import * as React from "react";
import {Table,TableHeader,TableBody,TableFooter,TableRow,TableHead,TableCell,TableCaption} from "./generated/components/table";
import cases from "../tests/fixtures/table-cases.json";
import spanCases from "../tests/fixtures/table-row-span-cases.json";
function TableRows({rows,selected,id,body="body",prefix=""}) {
 return <TableBody data-testid={id(body)}>{rows.map((row,index)=><TableRow key={index} data-testid={id(prefix+"row-"+index)} data-state={selected===index?"selected":undefined}>{row.map((cell,column)=><TableCell key={column} colSpan={cell.span||1} rowSpan={cell.rowSpan} data-testid={id(prefix+"cell-"+index+"-"+column)} style={{textAlign:cell.align||"left"}}>{cell.height ? <div style={{width:20,height:cell.height}}/> : cell.text}</TableCell>)}</TableRow>)}</TableBody>;
}
function InvoiceTable({node,mode}) {
 const id=(part)=>`${mode}-${node.id}-${part}`;
 return <section style={{width:node.width}}><h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500,marginBottom:8}}>{node.id}</h2>
  <Table data-testid={id("table")}>
   {(node.captions||[node.caption].filter(Boolean)).map((caption,index)=><TableCaption key={index} data-testid={id(node.captions?`caption-${index}`:"caption")}>{caption}</TableCaption>)}
   <TableHeader data-testid={id("header")}><TableRow data-testid={id("head-row")}>{node.head.map((label,index)=><TableHead key={index} data-testid={id(`head-${index}`)}>{label}</TableHead>)}</TableRow></TableHeader>
   <TableRows rows={node.rows} selected={node.selected} id={id}/>
   {node.secondRows&&<TableRows rows={node.secondRows} id={id} body="body-2" prefix="second-"/>}
   {node.footer&&<TableFooter data-testid={id("footer")}><TableRow data-testid={id("footer-row")}>{node.footer.map((cell,index)=><TableCell key={index} colSpan={cell.span||1} data-testid={id(`footer-cell-${index}`)} style={{textAlign:cell.align||"left"}}>{cell.text}</TableCell>)}</TableRow></TableFooter>}
  </Table></section>;
}
export function Tables({style,theme}) {
 const selectedCases = new URLSearchParams(location.search).has("rowSpans") ? spanCases : cases;
 return <main style={{display:"flex",width:1040,minHeight:1100}}>{["light","dark"].map(mode=><div key={mode} className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:520,padding:24,background:"var(--background)",color:"var(--foreground)",display:"flex",flexDirection:"column",gap:24}}>{selectedCases.map(node=><InvoiceTable key={node.id} node={node} mode={mode}/>)}</div>)}</main>;
}
