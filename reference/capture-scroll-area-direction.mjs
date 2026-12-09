import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-scroll-area.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
export function createDirectionServer(){
 return createServer({
  root,
  configFile:path.join(root,'vite.config.mjs'),
  cacheDir:path.join(repo,'artifacts','.vite-scroll-area-direction'),
  // A rebuild or dependency discovery can reload the document and reset its scroll state.
  server:{watch:null,ws:false},
  optimizeDeps:{
   entries:['scroll-area-direction.html'],
   include:['@base-ui/react/scroll-area','@base-ui/react/direction-provider'],
  },
 });
}
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});await page.waitForTimeout(100);}
async function state(page){return page.evaluate(()=>{
 const area=document.querySelector('[data-testid=area]'),viewport=area.querySelector('[data-slot=scroll-area-viewport]'),horizontal=area.querySelector('[data-testid=horizontal]');
 const box=e=>{if(!e)return null;const b=e.getBoundingClientRect();return{x:b.x,y:b.y,width:b.width,height:b.height}};
 return {cssDirection:getComputedStyle(viewport).direction,rawScrollLeft:viewport.scrollLeft,offset:Math.abs(viewport.scrollLeft),edges:{xStart:viewport.hasAttribute('data-overflow-x-start'),xEnd:viewport.hasAttribute('data-overflow-x-end')},horizontal:box(horizontal),thumb:box(horizontal.querySelector('[data-slot=scroll-area-thumb]')),content:box(area.querySelector('[data-testid=content]'))};
});}
async function capture(){
 const server=await createDirectionServer();let browser;
 try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const css of ['ltr','rtl'])for(const context of ['ltr','rtl'])for(const bar of ['ltr','rtl']){
  const scene=`direction-${css}-${context}-${bar}`,page=await browser.newPage({viewport:{width:540,height:320}});
  let navigations=0;
  page.on('framenavigated',frame=>{if(frame===page.mainFrame())navigations++;});
  const url=new URL(`scroll-area-direction.html?style=${style}&mode=${mode}&css=${css}&context=${context}&bar=${bar}`,server.resolvedUrls.local[0]);
  await page.goto(url.href);await page.getByTestId('area').waitFor();
  const phases=[],record=async op=>{await settle(page);const frame=`artifacts/browser-scroll-area-${style}-${mode}-${scene}-${op}.png`;await page.screenshot({path:path.join(repo,frame)});phases.push({op,frame,state:await state(page)});};
  for(const op of ['initial','move','context-flip','track','wheel','drag','context-reset','rewind','css-flip','move-flipped','css-flip-scrolled']){
   if(op==='move'||op==='move-flipped')await page.getByTestId('move').click();
   else if(op==='context-flip'||op==='context-reset')await page.getByTestId('context').click();
   else if(op==='rewind')await page.getByTestId('rewind').click();
   else if(op==='css-flip'||op==='css-flip-scrolled')await page.getByTestId('css').click();
   else if(op==='track'){
    const r=await page.getByTestId('horizontal').boundingBox(),t=await page.getByTestId('horizontal').locator('[data-slot=scroll-area-thumb]').boundingBox();
    const x=t.x>r.x+4?r.x+3:r.x+r.width-3;await page.mouse.click(x,r.y+r.height/2);
   }else if(op==='wheel'){
    const r=await page.getByTestId('horizontal').boundingBox();await page.mouse.move(r.x+r.width/2,r.y+r.height/2);await page.mouse.wheel(32,0);
   }else if(op==='drag'){
    const t=await page.getByTestId('horizontal').locator('[data-slot=scroll-area-thumb]').boundingBox(),x=t.x+t.width/2,y=t.y+t.height/2;
    await page.mouse.move(x,y);await page.mouse.down();await page.mouse.move(x+8,y);await page.mouse.up();
   }
   // Refresh through the public scroll event so this matrix isolates direction from the separate measurement-cache gate.
   await settle(page);await page.evaluate(()=>document.querySelector('[data-slot=scroll-area-viewport]').dispatchEvent(new Event('scroll')));
   await record(op);
  }
  if(navigations!==1)throw new Error(`Unexpected navigation during ${style} ${mode} ${scene}`);
  reports.push({style,mode,scene,phases});await page.close();console.log(`${style} ${mode} ${scene}: captured`);
 }
 const paths=['upstream/base/scroll-area.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/scroll-area-direction.tsx','reference/scroll-area-direction.html','reference/generate-scroll-area.mjs','reference/capture-scroll-area-direction.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts',
 'reference/vite.config.mjs','reference/cn.ts','reference/package.json','reference/package-lock.json','upstream/themes.ts','upstream/reference-globals.css','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf',
 ...['root/ScrollAreaRoot.mjs','viewport/ScrollAreaViewport.mjs','scrollbar/ScrollAreaScrollbar.mjs','thumb/ScrollAreaThumb.mjs','corner/ScrollAreaCorner.mjs','constants.mjs','utils/getOffset.mjs'].map(p=>'reference/node_modules/@base-ui/react/scroll-area/'+p),
 'reference/node_modules/@base-ui/react/utils/scrollEdges.mjs','reference/node_modules/@base-ui/react/direction-provider/DirectionProvider.mjs','reference/node_modules/@base-ui/react/internals/direction-context/DirectionContext.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-direction-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official direction scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
 }finally{await browser?.close();await server.close();}
}

if(import.meta.main)await capture();
