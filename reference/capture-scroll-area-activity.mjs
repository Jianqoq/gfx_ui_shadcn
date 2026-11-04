import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-scroll-area.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..'),server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),optimizeDeps:{include:['@base-ui/react/scroll-area']}});let browser;
async function state(page){return page.evaluate(()=>{
 const root=document.querySelector('[data-testid=area]'),viewport=root.querySelector('[data-slot=scroll-area-viewport]');
 const bar=axis=>root.querySelector(`[data-slot=scroll-area-scrollbar][data-orientation=${axis}]`);
 const x=bar('horizontal'),y=bar('vertical');
 const attrs=e=>e?Object.fromEntries([...e.attributes].filter(a=>/^data-(slot|orientation|scrolling|hovering|has-overflow-|overflow-)/.test(a.name)).map(a=>[a.name,a.value])):null;
 const attributes={root:attrs(root),viewport:attrs(viewport),vertical:attrs(y),horizontal:attrs(x),verticalThumb:attrs(y?.querySelector('[data-slot=scroll-area-thumb]')),horizontalThumb:attrs(x?.querySelector('[data-slot=scroll-area-thumb]'))};
 return {state:{offset:[Math.abs(viewport.scrollLeft),viewport.scrollTop],activity:{scrolling:root.hasAttribute('data-scrolling'),x:x?.hasAttribute('data-scrolling')??null,y:y?.hasAttribute('data-scrolling')??null,hovering:(x||y)?.hasAttribute('data-hovering')??null}},attributes};
});}
async function barBox(page,axis,thumb=false){return page.evaluate(({axis,thumb})=>{
 let e=document.querySelector(`[data-slot=scroll-area-scrollbar][data-orientation=${axis}]`);if(thumb)e=e?.querySelector('[data-slot=scroll-area-thumb]');if(!e)return null;const b=e.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};
},{axis,thumb});}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const scene of ['both','rtl','fit']){
  const page=await browser.newPage({viewport:{width:540,height:320}});await page.goto(`http://127.0.0.1:4185/scroll-area-activity.html?style=${style}&mode=${mode}&case=${scene}`);await page.getByTestId('area').waitFor();await page.evaluate(()=>document.fonts.ready);
  const phases=[],record=async op=>{await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));const frame=`artifacts/browser-scroll-area-${style}-${mode}-activity-${scene}-${op}.png`;await page.screenshot({path:path.join(repo,frame)});phases.push({op,frame,...await state(page)});};
  await page.mouse.move(500,280);await record('initial');
  await page.getByTestId('move').click();await record('programmatic');
  await page.mouse.move(100,100);await record('hover');
  await page.mouse.wheel(0,40);await record('wheel-y');
  await page.waitForTimeout(600);await record('settled-xy');
  await page.mouse.wheel(scene==='rtl'?-40:40,0);await record('wheel-x');
  await page.waitForTimeout(120);await record('after-120');
  await page.waitForTimeout(480);await record('settled-x');
  const h=await barBox(page,'horizontal');if(h){await page.mouse.move(h.x+h.width/2,h.y+h.height/2);await page.mouse.wheel(0,40);}await record('rail-wheel-y');
  if(h)await page.mouse.wheel(scene==='rtl'?-40:40,0);await record('rail-wheel-x');
  await page.waitForTimeout(600);await record('settled-rail');
  const t=await barBox(page,'vertical',true);if(t){await page.mouse.move(t.x+t.width/2,t.y+t.height/2);await page.mouse.down();}await record('thumb-down');
  if(t)await page.mouse.move(t.x+t.width/2,t.y+t.height/2+18,{steps:8});await record('thumb-drag');
  if(t)await page.mouse.up();await record('thumb-up');
  await page.mouse.move(500,280);await record('leave');
  reports.push({style,mode,scene:'activity-'+scene,phases});await page.close();console.log(`${style} ${mode} ${scene}: captured`);
 }
const paths=['upstream/base/scroll-area.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/scroll-area-activity.tsx','reference/scroll-area-activity.html','reference/generate-scroll-area.mjs','reference/capture-scroll-area-activity.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts',
 'reference/vite.config.mjs','reference/cn.ts','reference/package.json','reference/package-lock.json','upstream/themes.ts','upstream/reference-globals.css','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf',
 ...['root/ScrollAreaRoot.mjs','viewport/ScrollAreaViewport.mjs','scrollbar/ScrollAreaScrollbar.mjs','thumb/ScrollAreaThumb.mjs','corner/ScrollAreaCorner.mjs','constants.mjs','utils/getOffset.mjs'].map(p=>'reference/node_modules/@base-ui/react/scroll-area/'+p),
 'reference/node_modules/@base-ui/react/utils/scrollEdges.mjs', 'reference/node_modules/@base-ui/react/scroll-area/root/stateAttributes.mjs', 'reference/node_modules/@base-ui/react/internals/getStateAttributesProps.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-activity-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official activity scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
