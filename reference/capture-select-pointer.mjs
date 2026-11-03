import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname;
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});
let browser;
async function hit(page, position) {
 return page.evaluate(({x,y})=>{
  const el=document.elementFromPoint(x,y),item=el?.closest('[role=option]');
  const trigger=document.querySelector('[data-testid=light-selected-trigger]');
  const popup=document.querySelector('[data-testid=light-selected-content]');
  return {item:item?.getAttribute('data-testid')?.replace('light-selected-','')??null,
   selected:item?.getAttribute('aria-selected')==='true',
   disabled:item?.hasAttribute('data-disabled')||item?.getAttribute('aria-disabled')==='true',
   inTrigger:!!(el&&trigger?.contains(el)),inPopup:!!(el&&popup?.parentElement?.contains(el))};
 },position);
}
const specs=[
 {name:'quick-selected',hold:64,target:'stationary',open:true,value:'banana'},
 {name:'held-selected',hold:480,target:'stationary',open:false,value:'banana'},
 {name:'quick-neighbor',hold:64,start:'bottom',target:'stationary',open:true,value:'banana'},
 {name:'held-neighbor',hold:480,start:'bottom',target:'stationary',open:false,value:'blueberry'},
 {name:'short-drag',hold:48,start:'boundary',dy:2,open:true,value:'banana'},
 {name:'threshold-drag',hold:48,start:'boundary',dy:8,open:false,value:'blueberry'},
 {name:'drag-unselected',hold:48,target:'blueberry',open:false,value:'blueberry'},
 {name:'drag-return-selected',hold:48,target:'return',open:true,value:'banana'},
 {name:'disabled-release',hold:480,target:'apricot',open:true,value:'banana'},
 {name:'outside-release',hold:48,target:'outside',open:false,value:'banana'},
 {name:'boundary-release',hold:48,target:'boundary-outside',open:true,value:'banana'},
 {name:'regular-selected',origin:'banana',hold:32,target:'stationary',open:false,value:'banana'},
 {name:'regular-unselected',origin:'blueberry',hold:32,target:'stationary',open:false,value:'blueberry'},
 {name:'item-drag-neighbor',origin:'banana',hold:32,target:'blueberry',open:false,value:'blueberry'},
 {name:'item-drag-return',origin:'banana',hold:32,target:'return',open:false,value:'banana'}
];
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const results=[];
 for(const style of ['nova','vega'])for(const spec of specs){
  const page=await browser.newPage({viewport:{width:1040,height:1100},deviceScaleFactor:1});
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.clock.install();await page.clock.pauseAt(new Date(Date.now()+60000));
  await page.goto(`http://127.0.0.1:4185/?scene=selects&style=${style}&case=selected&mode=light`,{waitUntil:'networkidle'});
  await page.evaluate(()=>document.fonts.ready);
  const trigger=await page.getByTestId('light-selected-trigger').boundingBox();
  if(spec.origin){await page.getByTestId('light-selected-trigger').press('ArrowDown');await page.clock.runFor(16);}
  const origin=spec.origin?await page.getByTestId(`light-selected-${spec.origin}`).boundingBox():null;
  const start=origin?{x:origin.x+origin.width/2,y:origin.y+origin.height/2}:{x:trigger.x+trigger.width/2,y:spec.start==='bottom'?trigger.y+trigger.height-1:spec.start==='boundary'?trigger.y+trigger.height-3:trigger.y+trigger.height/2};
  await page.mouse.move(start.x,start.y);await page.mouse.down();await page.clock.runFor(spec.hold);
  let end={...start};
  if(spec.dy!==undefined)end.y+=spec.dy;
  if(['blueberry','apricot','return'].includes(spec.target)){
   const b=await page.getByTestId(`light-selected-${spec.target==='return'?'blueberry':spec.target}`).boundingBox();
   end={x:b.x+b.width/2,y:b.y+b.height/2};
  }
  if(spec.target==='outside')end={x:500,y:400};
  if(spec.target==='boundary-outside')end={x:trigger.x-1,y:start.y};
  const path=[];
  if(end.x!==start.x||end.y!==start.y){await page.mouse.move(end.x,end.y);path.push({...end,hit:await hit(page,end)});}
  if(spec.target==='return'){end={...start};await page.mouse.move(end.x,end.y);path.push({...end,hit:await hit(page,end)});}
  await page.clock.runFor(16);const release=await hit(page,end);await page.mouse.up();await page.clock.runFor(32);
  const state=await page.getByTestId('light-selected-state').textContent();
  const result={open:await page.getByTestId('light-selected-trigger').getAttribute('aria-expanded')==='true',...JSON.parse(state)};
  assert.equal(result.open,spec.open,`${style} ${spec.name}: ${JSON.stringify(result)}`);
  assert.equal(result.value,spec.value,`${style} ${spec.name}: ${JSON.stringify(result)}`);
  assert.deepEqual(errors,[]);
  results.push({style,name:spec.name,origin:spec.origin??null,hold:spec.hold,trigger,start,path,release,result});
  await page.close();
 }
 await fs.writeFile(path.join(root,'../tests/fixtures/select-pointer-browser.json'),JSON.stringify(results,null,2)+'\n');
 console.log(`${results.length} actual official pointer guard/drag/release outcomes with a controlled browser clock`);
}finally{await browser?.close();await server.close();}
