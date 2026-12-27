// Independent oracle: invoke the pinned Base UI safePolygon directly, with controlled time/targets.
import fs from "node:fs/promises";
import {safePolygon} from "./node_modules/@base-ui/react/utils/popups/interactions/safePolygon.js";
let now=0,next=0;const timers=new Map();globalThis.setTimeout=(callback,delay)=>{const id=++next;timers.set(id,{callback,delay});return id;};globalThis.clearTimeout=id=>timers.delete(id);Object.defineProperty(globalThis,"performance",{value:{now:()=>now},configurable:true});
class Element {constructor(rect){this.rect=rect;this.ownerDocument={defaultView:globalThis};}contains(target){return target===this;}getBoundingClientRect(){const r=this.rect;return{...r,left:r.x,top:r.y,right:r.x+r.width,bottom:r.y+r.height};}}globalThis.window=globalThis;globalThis.Node=Element;globalThis.Element=Element;globalThis.HTMLElement=Element;
const inside=(p,r)=>p[0]>=r.x&&p[0]<=r.x+r.width&&p[1]>=r.y&&p[1]<=r.y+r.height;
const cases=[];const anchor={x:100,y:100,width:80,height:30};
for(const side of ["top","right","bottom","left"])for(const [width,height] of [[120,80],[40,20]]) {
 const popup={width,height,x:side==="right"?184:side==="left"?96-width:100+(80-width)/2,y:side==="top"?96-height:side==="bottom"?134:100+(30-height)/2};
 const origins=side==="top"?[[140,98],[102,98],[178,98],[80,90],[140,131]]:side==="bottom"?[[140,132],[102,132],[178,132],[80,140],[140,99]]:side==="left"?[[98,115],[98,102],[98,128],[80,140],[181,115]]:[[182,115],[182,102],[182,128],[190,140],[99,115]];
 for(const origin of origins)for(let ix=0;ix<9;ix++)for(let iy=0;iy<7;iy++) {
  now=0;timers.clear();let closed=false;const ref=new Element(anchor),float=new Element(popup),outside=new Element({x:-999,y:-999,width:1,height:1});
  const handler=safePolygon()({x:origin[0],y:origin[1],placement:side,elements:{domReference:ref,floating:float},onClose(){closed=true;}});
  const probe=[60+ix*20,40+iy*24],points=[origin,probe,[probe[0]+0.05,probe[1]+0.05]],steps=[],expected=[];
  for(let index=0;index<points.length;index++) {
   const point=points[index];now=[0,10,35][index];const over=index===0?"reference":inside(point,popup)?"floating":inside(point,anchor)?"reference":"outside";
   const type=index===0?"mouseleave":"mousemove",related=index===0&&inside(point,popup)?"floating":null;
   handler({type,target:over==="reference"?ref:over==="floating"?float:outside,relatedTarget:related?float:outside,clientX:point[0],clientY:point[1]});
   steps.push({point,time:now,over,leave:type==="mouseleave",relatedFloating:!!related});expected.push({closed,wait:timers.size>0});if(closed)break;
  }
  cases.push({anchor,popup,side,origin,steps,expected});
 }
}
await fs.writeFile(new URL("../tests/fixtures/hover-corridor-cases.json",import.meta.url),JSON.stringify(cases)+"\n");console.log(`${cases.length} pinned safe-polygon paths`);
