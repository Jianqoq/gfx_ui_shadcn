import * as React from "react";
import {Pagination,PaginationContent,PaginationItem,PaginationLink,PaginationPrevious,PaginationNext,PaginationEllipsis} from "./generated/components/pagination";
export function PaginationScene({style,theme}) {
  return <div style={{display:"flex",width:"100%",height:440}}>{["light","dark"].map(mode=><Panel key={mode} mode={mode} style={style} theme={theme}/>)}</div>;
}
function Panel({mode,style,theme}) {
  const [page,setPage]=React.useState(2),[count,setCount]=React.useState(0);
  const blankLabels = new URLSearchParams(location.search).has("blank-labels");
  const click=(value:number)=>(e:React.MouseEvent)=>{e.preventDefault();setPage(value);setCount(n=>n+1)};
  const row=(name:string,rtl=false)=><Pagination data-testid={`${mode}-${name}`} dir={rtl?"rtl":undefined}><PaginationContent>
    <PaginationItem><PaginationPrevious href="#previous" onClick={click(page-1)} data-testid={`${mode}-${name}-previous`}/></PaginationItem>
    {[1,2,3].map(n=><PaginationItem key={n}><PaginationLink href={`#page-${n}`} isActive={page===n} onClick={click(n)} data-testid={`${mode}-${name}-${n}`}>{n}</PaginationLink></PaginationItem>)}
    <PaginationItem><PaginationEllipsis data-testid={`${mode}-${name}-ellipsis`}/></PaginationItem>
    <PaginationItem><PaginationNext href="#next" onClick={click(page+1)} data-testid={`${mode}-${name}-next`}/></PaginationItem>
  </PaginationContent></Pagination>;
  return <section className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"50%",padding:24,background:"var(--background)",color:"var(--foreground)",display:"flex",flexDirection:"column",gap:24}}>
    <h2 style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Pagination</h2>{row("pages")}{row("rtl",true)}
    <Pagination aria-label="Page size examples"><PaginationContent>{["xs","sm","default","lg","icon-xs","icon-sm","icon","icon-lg"].map(size=><PaginationItem key={size}><PaginationLink href="#size" size={size} data-testid={`${mode}-size-${size}`} onClick={e=>e.preventDefault()}>8</PaginationLink></PaginationItem>)}</PaginationContent></Pagination>
    <Pagination aria-label="Custom labels"><PaginationContent><PaginationItem><PaginationPrevious href="#custom" text={blankLabels ? "" : "Back"} data-testid={`${mode}-custom-previous`}/></PaginationItem><PaginationItem><PaginationNext href="#custom" text={blankLabels ? " \t\n " : "Forward"} data-testid={`${mode}-custom-next`}/></PaginationItem></PaginationContent></Pagination>
    <Pagination data-testid={`${mode}-ranges`} aria-label="Result ranges" style={{width:240}}>
      <PaginationContent>
        {["  1   –\t10  ", "11\u00a0–\u00a020", "21 \r\n– 30"].map((label, index) =>
          <PaginationItem key={index}>
            <PaginationLink href={`#range-${index+1}`} size="default" isActive={page === index+1}
              data-testid={`${mode}-range-${index+1}`} aria-label={index === 2 ? "Results 21 to 30" : undefined}
              onClick={click(index+1)}>{label}</PaginationLink>
          </PaginationItem>)}
      </PaginationContent>
    </Pagination>
    <div data-testid={`${mode}-status`}>Page {page} / {count} activations</div>
  </section>;
}
