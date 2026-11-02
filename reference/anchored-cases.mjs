// Golden geometry from the installed, pinned Floating UI algorithm used by Base UI 1.6.
// No browser/JS runs in the native implementation. This is an independent test oracle only.
import fs from "node:fs/promises";
import {computePosition,offset,flip,shift,limitShift,arrow,hide} from "@floating-ui/core";
const cases=[];
for(const viewport of [[960,720],[320,240],[120,80]])
 for(const [anchor,size] of [
  [[50,40,32,24],[288,150]],[[0,0,16,16],[72,96]],[[viewport[0]-30,viewport[1]-24,24,18],[288,150]],
  [[viewport[0]/2,viewport[1]/2,4,4],[72,96]],[[-20,30,10,10],[288,150]],[[40,-20,16,8],[400,350]],
  [[viewport[0]+5,40,24,18],[72,96]],[[40,viewport[1]+5,24,18],[288,150]],
  [[30.25,20.75,16.5,24.25],[188.5,77.25]],[[0,0,0,0],[288,150]],[[3,3,1,1],[8,8]],[[10,20,400,300],[72,96]],
 ]) for(const direction of ["ltr","rtl"]) for(const sideParam of ["top","right","bottom","left","inline-start","inline-end"])
  for(const align of ["start","center","end"]) for(const [sideOffset,alignOffset] of [[4,0],[0,12],[-8,-12]]) {
   const rtl=direction==="rtl";
   const side=sideParam==="inline-start"?(rtl?"right":"left"):sideParam==="inline-end"?(rtl?"left":"right"):sideParam;
   const placement=side+(align==="center"?"":`-${align}`);
   const padding={top:5+(sideParam==="bottom"?1:0),right:5+(sideParam==="left"?1:0),bottom:5+(sideParam==="top"?1:0),left:5+(sideParam==="right"?1:0)};
   const float={clientWidth:size[0],clientHeight:size[1]},point={x:anchor[0],y:anchor[1],width:anchor[2],height:anchor[3]};
   const sh=shift({padding,limiter:limitShift()});
   const fl=flip({padding:Object.fromEntries(Object.entries(padding).map(([k,v])=>[k,v+1])),crossAxis:"alignment",fallbackAxisSideDirection:"end"});
   const result=await computePosition({},float,{placement,platform:{
    getElementRects:()=>({reference:point,floating:{x:0,y:0,width:size[0],height:size[1]}}),
    getClippingRect:()=>({x:0,y:0,width:viewport[0],height:viewport[1]}),
    isRTL:()=>rtl,isElement:()=>false,getOffsetParent:()=>null,getDocumentElement:()=>({}),getDimensions:()=>({width:0,height:0}),
   },middleware:[offset({mainAxis:sideOffset,crossAxis:alignOffset,alignmentAxis:alignOffset}),...(align==="center"?[sh,fl]:[fl,sh]),arrow({element:{},padding:5}),hide()]});
   const rendered=result.placement.split("-")[0];const ar=result.middlewareData.arrow;
   const origin={top:[ar?.x||0,size[1]+sideOffset],bottom:[ar?.x||0,-sideOffset],left:[size[0]+sideOffset,ar?.y||0],right:[-sideOffset,ar?.y||0]}[rendered];
   cases.push({anchor,size,viewport,direction,side:sideParam,align,sideOffset,alignOffset,
    expected:{x:result.x,y:result.y,side:rendered,align:result.placement.split("-")[1]||"center",origin,anchor_hidden:!!result.middlewareData.hide?.referenceHidden||(anchor.every(n=>n===0))}});
  }
await fs.writeFile(new URL("../tests/fixtures/anchored-cases.json",import.meta.url),JSON.stringify(cases)+"\n");
console.log(`${cases.length} pinned offset/flip/shift/zero-arrow/hide geometry cases`);
