import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-scroll-area.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const server=await createServer({
 root,configFile:path.join(root,'vite.config.mjs'),
 cacheDir:path.join(repo,'artifacts','.vite-scroll-area-text-direction'),
 server:{watch:null,ws:false},
 optimizeDeps:{entries:['scroll-area-text-direction.html'],include:['@base-ui/react/scroll-area','@base-ui/react/direction-provider']},
});
let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});await page.waitForTimeout(50);}
async function state(page){return page.evaluate(()=>{
 const viewport=document.querySelector('[data-slot=scroll-area-viewport]'),body=document.querySelector('[data-testid=body]'),node=body.firstChild;
 let start=0;const fragments=[];
 for(const line of node.textContent.split('\n')){
  const r=document.createRange();r.setStart(node,start);r.setEnd(node,start+line.length);fragments.push([...r.getClientRects()].map(b=>({x:b.x,width:b.width})));start+=line.length+1;
 }
 const b=body.getBoundingClientRect();
 return {cssDirection:getComputedStyle(viewport).direction,paragraphDirection:getComputedStyle(body).direction,offset:[Math.abs(viewport.scrollLeft),viewport.scrollTop],content:{x:b.x,y:b.y,width:b.width,height:b.height},fragments};
});}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const variants=['ltr','rtl'].flatMap(css=>[...['inherit','start','end','left','right','center'].map(a=>`${css}-${a}`),...['ltr','rtl','auto'].map(d=>`${css}-body-${d}`)]);
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const variant of variants){
  const scene=`text-direction-${variant}`,page=await browser.newPage({viewport:{width:540,height:320}});
  let navigations=0;
  page.on('framenavigated',frame=>{if(frame===page.mainFrame())navigations++;});
  const url=new URL(`scroll-area-text-direction.html?style=${style}&mode=${mode}&case=${variant}`,server.resolvedUrls.local[0]);
  await page.goto(url.href);await page.getByTestId('area').waitFor();
  const phases=[];
  for(const op of ['initial','move','context-flip','resize','css-flip','move-flipped','context-reset']){
   if(op==='move'||op==='move-flipped')await page.getByTestId('move').click();
   else if(op==='context-flip'||op==='context-reset')await page.getByTestId('context').click();
   else if(op==='resize')await page.getByTestId('resize').click();
   else if(op==='css-flip')await page.getByTestId('css').click();
   await settle(page);await page.getByTestId('read').click();await settle(page);
   const frame=`artifacts/browser-scroll-area-${style}-${mode}-${scene}-${op}.png`;await page.screenshot({path:path.join(repo,frame)});phases.push({op,frame,state:await state(page)});
  }
  if(navigations!==1)throw new Error(`Unexpected navigation during ${style} ${mode} ${variant}`);
  reports.push({style,mode,scene,phases});await page.close();console.log(`${style} ${mode} ${variant}: captured`);
 }
 const paths=['upstream/base/scroll-area.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/scroll-area-text-direction.tsx','reference/scroll-area-text-direction.html','reference/generate-scroll-area.mjs','reference/capture-scroll-area-text-direction.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts',
 'reference/vite.config.mjs','reference/cn.ts','reference/package.json','reference/package-lock.json','upstream/themes.ts','upstream/reference-globals.css','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf',
 ...['root/ScrollAreaRoot.mjs','viewport/ScrollAreaViewport.mjs','scrollbar/ScrollAreaScrollbar.mjs','thumb/ScrollAreaThumb.mjs','corner/ScrollAreaCorner.mjs','constants.mjs','utils/getOffset.mjs'].map(p=>'reference/node_modules/@base-ui/react/scroll-area/'+p),
 'reference/node_modules/@base-ui/react/direction-provider/DirectionProvider.mjs','reference/node_modules/@base-ui/react/internals/direction-context/DirectionContext.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-text-direction-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official text direction scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
