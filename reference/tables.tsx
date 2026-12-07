import * as React from "react";
import {Table,TableHeader,TableBody,TableFooter,TableRow,TableHead,TableCell,TableCaption} from "./generated/components/table";
import {Button} from "./generated/components/button";
import {Checkbox} from "./generated/components/checkbox";
import cases from "../tests/fixtures/table-cases.json";
import spanCases from "../tests/fixtures/table-row-span-cases.json";
import sectionCases from "../tests/fixtures/table-section-cases.json";
import controlCases from "../tests/fixtures/table-control-cases.json";
import rtlCases from "../tests/fixtures/table-rtl-cases.json";
import columnCases from "../tests/fixtures/table-column-cases.json";
import collapseCases from "../tests/fixtures/table-column-collapse-cases.json";
import paintCases from "../tests/fixtures/table-column-paint-cases.json";
import sizingCases from "../tests/fixtures/table-inline-sizing-cases.json";
import blockSizingCases from "../tests/fixtures/table-block-sizing-cases.json";
import captionSizingCases from "../tests/fixtures/table-caption-sizing-cases.json";
import wrappingCases from "../tests/fixtures/table-cell-wrapping-cases.json";
import mixedFlowCases from "../tests/fixtures/table-mixed-flow-cases.json";
import keyboardCases from "../tests/fixtures/table-keyboard-cases.json";
import dualScrollCases from "../tests/fixtures/table-dual-scroll-cases.json";
import nestedScrollCases from "../tests/fixtures/table-nested-scroll-cases.json";
import headerRoleCases from "../tests/fixtures/table-header-role-cases.json";
function CellContent({cell,id}) {
 const [open,setOpen]=React.useState(false);
 if(cell.table) return <TableViewport node={cell.table} prefix={id+"-inner"}/>;
 if(cell.flowContent) {
  const items = cell.flowContent.map(item => {
   const name = id+"-"+item.id;
   if(item.control==="expand") return <Button key={item.id} data-testid={name+"-control"} style={{verticalAlign:"top"}} aria-expanded={open} onClick={()=>setOpen(!open)}>{item.text}</Button>;
   const style = {width:item.width,height:item.height,background:"var(--muted-foreground)"};
   if(item.kind==="block") return <div key={item.id} data-testid={name} style={style}/>;
   if(item.kind==="absolute") return <span key={item.id} data-testid={name} style={{...style,position:"absolute",left:136,top:4}}/>;
   return <span key={item.id} data-testid={name} style={{...style,display:"inline-block",verticalAlign:"top"}}/>;
  });
  return cell.flowContent.some(item=>item.kind==="absolute") ? <div style={{position:"relative"}}>{items}</div> : items;
 }
 if(cell.control==="checkbox") return <div style={{display:"flex"}}><Checkbox data-testid={id+"-control"} aria-label="Select"/></div>;
 if(cell.control==="expand") return <div style={{display:"flex"}}><Button data-testid={id+"-control"} aria-expanded={open} onClick={()=>setOpen(!open)}>{cell.text}</Button></div>;
 if(cell.contentInlineSizing) return <div data-testid={id+"-content"} style={{...cell.contentInlineSizing,background:"var(--muted-foreground)"}}><div style={{width:cell.width,height:cell.height}}/></div>;
 if(cell.width && cell.height) return <span data-testid={id+"-content"} style={{display:"inline-block",verticalAlign:"top",width:cell.width,height:cell.height,background:"var(--muted-foreground)"}}/>;
 return cell.height ? <div style={{width:20,height:cell.height}}/> : cell.text??cell;
}
function TableRows({rows,selected,id,name="body",prefix="",kind="body",blockSizing,background}) {
 const Group = {header:TableHeader,body:TableBody,footer:TableFooter}[kind];
 const Cell = kind==="header" ? TableHead : TableCell;
 return <Group data-testid={id(name)} style={{...blockSizing,backgroundColor:background}}>
  {rows.map((row,index)=>{
   const cells=Array.isArray(row)?row:row.cells;
   return <TableRow key={index} data-testid={id(prefix+"row-"+index)}
    data-state={selected===index?"selected":undefined} style={{...row.blockSizing,backgroundColor:row.background}}>
    {cells.map((cell,column)=>{
     const name=id(prefix+"cell-"+index+"-"+column);
     return <Cell key={column} colSpan={cell.span||1} rowSpan={cell.rowSpan}
      data-testid={name} style={{...cell.inlineSizing,...cell.blockSizing,backgroundColor:cell.background,textAlign:cell.align,
       whiteSpace:cell.wrap?"normal":undefined,overflowWrap:cell.wrap==="anywhere"?"anywhere":undefined}}>
      <CellContent cell={cell} id={name}/>
     </Cell>;
    })}
   </TableRow>;
  })}
 </Group>;
}
function columnBackground(value) {
 if(typeof value==="string") return {backgroundColor:value};
 if(value?.image) return {backgroundImage:'url("data:image/png;base64,'+value.data+'")',backgroundSize:"100% 100%"};
 if(value?.colors) return {backgroundImage:"linear-gradient(to "+(value.axis==="x"?"right":"bottom")+" in srgb,"+value.colors.join(",")+")"};
 return {};
}
function TableViewport({node,prefix}) {
 const id=(part)=>`${prefix}-${part}`;
 const table = <Table data-testid={id("table")} dir={node.gridDirection} style={{...node.inlineSizing,...node.blockSizing,backgroundColor:node.background}}>
   {(node.captions||[node.caption].filter(Boolean)).map((caption,index)=>
    <TableCaption key={index} data-testid={id(node.captions?`caption-${index}`:"caption")} dir={caption.dir} style={caption.style}>
     {caption.text??caption}
    </TableCaption>
   )}
   {node.columnGroups?.map((group,index)=><colgroup key={index} span={group.columns?undefined:group.span} style={{...group.inlineSizing,...columnBackground(group.background),visibility:group.visibility}}>
    {group.columns?.map((column,index)=><col key={index} span={column.span} style={{...column.inlineSizing,...columnBackground(column.background),visibility:column.visibility}}/>)}
   </colgroup>)}
   {node.sections ? node.sections.map(section=><TableRows key={section.id} rows={section.rows} name={section.id} prefix={section.id+"-"} kind={section.kind} id={id} blockSizing={section.blockSizing} background={section.background}/>) : <>
    <TableHeader data-testid={id("header")}><TableRow data-testid={id("head-row")}>{node.head.map((cell,index)=><TableHead key={index} data-testid={id(`head-${index}`)} style={{...cell.inlineSizing,textAlign:cell.align}}><CellContent cell={cell} id={id(`head-${index}`)}/></TableHead>)}</TableRow></TableHeader>
    <TableRows rows={node.rows} selected={node.selected} id={id}/>
    {node.secondRows&&<TableRows rows={node.secondRows} id={id} name="body-2" prefix="second-"/>}
    {node.footer&&<TableFooter data-testid={id("footer")}><TableRow data-testid={id("footer-row")}>{node.footer.map((cell,index)=><TableCell key={index} colSpan={cell.span||1} data-testid={id(`footer-cell-${index}`)} style={cell.align ? {textAlign:cell.align} : undefined}>{cell.text}</TableCell>)}</TableRow></TableFooter>}
   </>}
  </Table>;
 return node.viewportHeight!=null ? <div dir={node.direction} style={{height:node.viewportHeight,width:node.viewportWidth}} ref={element=>{
    if(element?.firstElementChild instanceof HTMLElement) element.firstElementChild.style.height="100%";
  }}>{table}</div> : node.direction ? <div dir={node.direction}>{table}</div> : table;
}
function InvoiceTable({node,mode}) {
 return <section style={{width:node.width}}><h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500,marginBottom:8}}>{node.id}</h2>
  <TableViewport node={node} prefix={`${mode}-${node.id}`}/></section>;
}
function HeaderRoleTable({node,mode}) {
 return <Table data-testid={mode+"-"+node.id+"-table"}>
  <TableCaption>{node.id}</TableCaption>
  <TableBody><TableRow>{node.cells.map((cell,index)=>{
   const Cell=cell.role ? TableHead : TableCell;
   return <Cell key={index} data-testid={mode+"-"+node.id+"-"+index} scope={cell.scope} hidden={cell.hidden}>{cell.text}</Cell>;
  })}</TableRow></TableBody>
 </Table>;
}
export function Tables({style,theme}) {
 const params = new URLSearchParams(location.search);
 const headerRoles=params.has("headerRoles");
 const captionSizing=params.has("captionSizing");
 const collapse=params.has("columnCollapse");
 const keyboard=params.has("keyboard");
 const nestedScroll=params.has("nestedScroll");
 const selectedCases = headerRoles ? headerRoleCases : nestedScroll ? nestedScrollCases : params.has("dualScroll") ? dualScrollCases : keyboard ? keyboardCases : params.has("mixedFlow") ? mixedFlowCases : params.has("wrapping") ? wrappingCases : captionSizing ? captionSizingCases : params.has("blockSizing") ? blockSizingCases : params.has("sizing") ? sizingCases : collapse ? collapseCases : params.has("columnPaint") ? paintCases : params.has("columns") ? columnCases : params.has("rtl") ? rtlCases : params.has("controls") ? controlCases : params.has("sections") ? sectionCases : params.has("rowSpans") ? spanCases : cases;
 const Case=headerRoles ? HeaderRoleTable : InvoiceTable;
 return <main style={{display:"flex",width:1040,minHeight:(captionSizing||collapse)?1344:1100}}>{["light","dark"].map(mode=><div key={mode} className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:520,padding:24,background:"var(--background)",color:"var(--foreground)",display:"flex",flexDirection:"column",gap:24}}>
  {(keyboard || nestedScroll) && <Button data-testid={mode+"-keyboard-before"} style={{alignSelf:"start"}}>Before</Button>}
  {selectedCases.map(node=><Case key={node.id} node={node} mode={mode}/>)}
  {(keyboard || nestedScroll) && <Button data-testid={mode+"-keyboard-after"} style={{alignSelf:"start"}}>After</Button>}
 </div>)}</main>;
}
