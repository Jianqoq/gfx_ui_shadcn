// Independent Floating UI 1.8 oracle for visible arrows and DOM integer client boxes.
import fs from 'node:fs/promises';
import {computePosition,offset,flip,shift,limitShift,arrow,hide} from '@floating-ui/core';
const cases=[];
for(const viewport of [[960,720],[320,240],[120,80]])
 for(const [anchor,size] of [[[50,40,32,24],[62.46875,28]],[[viewport[0]-12,viewport[1]-10,2,4],[188.5,77.25]],[[3,3,1,1],[8,8]],[[-20,30,10,10],[288,150]],[[30.25,20.75,16.5,24.25],[188.5,77.25]],[[0,0,0,0],[400,350]]])
 for(const direction of ['ltr','rtl'])for(const flow of ['ltr','rtl'])for(const sideParam of ['top','right','bottom','left','inline-start','inline-end'])for(const align of ['start','center','end'])for(const [sideOffset,alignOffset] of [[4,0],[-8,12]])for(const arrowSize of [[10,10],[13.25,5.5]])for(const integerClient of [false,true]) {
  const rtl=direction==='rtl',side=sideParam==='inline-start'?(rtl?'right':'left'):sideParam==='inline-end'?(rtl?'left':'right'):sideParam;
  const client=integerClient?size.map(Math.round):size;
  const float={clientWidth:client[0],clientHeight:client[1]},point={x:anchor[0],y:anchor[1],width:anchor[2],height:anchor[3]};
  const padding={top:5+(sideParam==='bottom'?1:0),right:5+(sideParam==='left'?1:0),bottom:5+(sideParam==='top'?1:0),left:5+(sideParam==='right'?1:0)};
  const sh=shift({padding,limiter:limitShift()}),fl=flip({padding:Object.fromEntries(Object.entries(padding).map(([k,v])=>[k,v+1])),crossAxis:'alignment',fallbackAxisSideDirection:'end'});
  const r=await computePosition({},float,{placement:side+(align==='center'?'':'-'+align),platform:{getElementRects:()=>({reference:point,floating:{x:0,y:0,width:size[0],height:size[1]}}),getClippingRect:()=>({x:0,y:0,width:viewport[0],height:viewport[1]}),isRTL:()=>flow==='rtl',isElement:()=>false,getOffsetParent:()=>null,getDocumentElement:()=>({}),getDimensions:()=>({width:arrowSize[0],height:arrowSize[1]})},middleware:[offset({mainAxis:sideOffset,crossAxis:alignOffset,alignmentAxis:alignOffset}),...(align==='center'?[sh,fl]:[fl,sh]),arrow({element:{},padding:5}),hide()]});
  const rendered=r.placement.split('-')[0],vertical=rendered==='top'||rendered==='bottom',ar=r.middlewareData.arrow,arrowOffset=ar[vertical?'x':'y'],center=arrowOffset+arrowSize[vertical?0:1]/2;
  const origin={top:[center,size[1]+sideOffset],bottom:[center,-sideOffset],left:[size[0]+sideOffset,center],right:[-sideOffset,center]}[rendered];
  cases.push({anchor,size,viewport,direction,flow,side:sideParam,align,sideOffset,alignOffset,arrowSize,client,expected:{x:r.x,y:r.y,side:rendered,align:r.placement.split('-')[1]||'center',origin,arrowOffset,anchor_hidden:!!r.middlewareData.hide?.referenceHidden||anchor.every(n=>n===0)}});
 }
await fs.writeFile(new URL('../tests/fixtures/anchored-arrow-cases.json',import.meta.url),JSON.stringify(cases)+'\n');console.log(`${cases.length} actual Floating UI visible-arrow cases`);
