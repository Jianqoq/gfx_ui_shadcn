import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-scroll-area.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..'),server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),optimizeDeps:{include:['@base-ui/react/scroll-area']}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});await page.waitForTimeout(120);}
async function state(page){return page.evaluate(()=>{
 const area=document.querySelector('[data-testid=area]'),viewport=area.querySelector('[data-slot=scroll-area-viewport]');
 const box=e=>{if(!e)return null;const b=e.getBoundingClientRect();return{x:b.x,y:b.y,width:b.width,height:b.height}};
 const css=getComputedStyle(area);
 return {corner:[parseFloat(css.getPropertyValue('--scroll-area-corner-width')),parseFloat(css.getPropertyValue('--scroll-area-corner-height'))],viewport:box(viewport),offset:[Math.abs(viewport.scrollLeft),viewport.scrollTop],vertical:box(area.querySelector('[data-slot=scroll-area-scrollbar]:not([data-extra])')),base:box(area.querySelector('[data-extra=base]')),extra:box(area.querySelector('[data-extra=part]'))};
});}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const scene of ['horizontal','vertical']){
  const page=await browser.newPage({viewport:{width:540,height:320}});await page.goto(`http://127.0.0.1:4185/scroll-area-composition.html?style=${style}&mode=${mode}&case=${scene}`);await page.getByTestId('area').waitFor();
  const phases=[],record=async op=>{await settle(page);const frame=`artifacts/browser-scroll-area-${style}-${mode}-composition-${scene}-${op}.png`;await page.screenshot({path:path.join(repo,frame)});phases.push({op,frame,state:await state(page)});};
  for(const op of ['initial','move','hide','hide-flush','show','show-flush','fit','fit-flush','grow','grow-flush']){
   if(op==='move'||op==='fit'||op==='grow')await page.getByTestId(op).click();
   else if(op==='hide'||op==='show')await page.getByTestId('toggle').click();
   else if(op.endsWith('-flush'))await page.evaluate(()=>{
    const viewport=document.querySelector('[data-slot=scroll-area-viewport]');
    const y=viewport.scrollTop,max=viewport.scrollHeight-viewport.clientHeight;
    if(max>0){
     viewport.scrollTop=y<max?y+1:y-1;
     viewport.scrollTop=y;
    }
   });
   await record(op);
  }
  reports.push({style,mode,scene:'composition-'+scene,phases});await page.close();console.log(`${style} ${mode} ${scene}: captured`);
 }
const paths=['upstream/base/scroll-area.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/scroll-area-composition.tsx','reference/scroll-area-composition.html','reference/generate-scroll-area.mjs','reference/capture-scroll-area-composition.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts',
 'reference/vite.config.mjs','reference/cn.ts','reference/package.json','reference/package-lock.json','upstream/themes.ts','upstream/reference-globals.css','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf',
 ...['root/ScrollAreaRoot.mjs','viewport/ScrollAreaViewport.mjs','scrollbar/ScrollAreaScrollbar.mjs','thumb/ScrollAreaThumb.mjs','corner/ScrollAreaCorner.mjs','constants.mjs','utils/getOffset.mjs'].map(p=>'reference/node_modules/@base-ui/react/scroll-area/'+p),
 'reference/node_modules/@base-ui/react/utils/scrollEdges.mjs', 'reference/node_modules/@base-ui/utils/useMergedRefs.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-composition-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official composition scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
