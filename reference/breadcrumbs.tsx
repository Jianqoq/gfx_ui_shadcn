import * as React from "react";
import {Breadcrumb,BreadcrumbList,BreadcrumbItem,BreadcrumbLink,BreadcrumbPage,BreadcrumbSeparator,BreadcrumbEllipsis} from "./generated/components/breadcrumb";
export function Breadcrumbs({style,theme}) {
 const parameters=new URLSearchParams(location.search),mode=parameters.get("mode")||"light",custom=parameters.get("customColor")==="1";
 const [events,setEvents]=React.useState("");window.breadcrumbState={events};
 const navigate=e=>{e.preventDefault();const href=e.currentTarget.getAttribute("href");setEvents(v=>v+href+";");};
 return <main className={`style-${style} ${mode==="dark"?"dark":""}`} style={{...theme(mode),width:"100vw",height:"100vh",padding:24,display:"flex",flexDirection:"column",gap:24,alignItems:"flex-start",background:"var(--background)",color:"var(--foreground)"}}>
  <h2 data-testid="heading" style={{fontSize:16,lineHeight:"24px",fontWeight:500}}>Breadcrumb</h2>
  <Breadcrumb data-testid="breadcrumb" style={{width:"100%"}}><BreadcrumbList data-testid="list" style={{width:"100%",color:custom?"#b42318":undefined}}>
   <BreadcrumbItem data-testid="first"><BreadcrumbLink href="#home" data-testid="home" onClick={navigate}>Home</BreadcrumbLink></BreadcrumbItem>
   <BreadcrumbSeparator data-testid="sep1"/><BreadcrumbItem data-testid="collapsed"><BreadcrumbEllipsis data-testid="more"/></BreadcrumbItem><BreadcrumbSeparator data-testid="sep2"/>
   <BreadcrumbItem data-testid="middle"><BreadcrumbLink href="#components" data-testid="docs" onClick={navigate}>Components</BreadcrumbLink></BreadcrumbItem><BreadcrumbSeparator data-testid="sep3"/>
   <BreadcrumbItem data-testid="last"><BreadcrumbPage data-testid="page">Breadcrumb</BreadcrumbPage></BreadcrumbItem>
  </BreadcrumbList></Breadcrumb>
  <Breadcrumb aria-label="Library location" data-testid="custom" style={{width:"100%"}}><BreadcrumbList data-testid="custom-list" style={{width:"100%"}}>
   <BreadcrumbItem><BreadcrumbLink data-testid="placeholder">Library</BreadcrumbLink></BreadcrumbItem><BreadcrumbSeparator>/</BreadcrumbSeparator><BreadcrumbItem><BreadcrumbPage data-testid="custom-page">Documentation</BreadcrumbPage></BreadcrumbItem>
  </BreadcrumbList></Breadcrumb>
  <div data-testid="status">Ready</div>
 </main>;
}
