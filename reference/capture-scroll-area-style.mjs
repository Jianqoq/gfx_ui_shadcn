import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-scroll-area.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..'),server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),optimizeDeps:{include:['@base-ui/react/scroll-area']}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});await page.waitForTimeout(120);}
async function state(page){return page.evaluate(()=>{
 const area=document.querySelector('[data-testid=area]'),viewport=area.querySelector('[data-slot=scroll-area-viewport]'),content=area.querySelector('[data-testid=content]');
 const box=e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height}};
 const bar=axis=>{const e=area.querySelector(`[data-slot=scroll-area-scrollbar][data-orientation=${axis}]`);return e?{box:box(e),thumb:box(e.querySelector('[data-slot=scroll-area-thumb]'))}:null;};
 return {viewport:box(viewport),content:box(content),offset:[Math.abs(viewport.scrollLeft),viewport.scrollTop],tabIndex:viewport.tabIndex,focused:document.activeElement===viewport,vertical:bar('vertical'),horizontal:bar('horizontal')};
});}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const scene of ['vertical','both','rtl','thumb']){
  const page=await browser.newPage({viewport:{width:540,height:320}});await page.goto(`http://127.0.0.1:4185/scroll-area-style.html?style=${style}&mode=${mode}&case=${scene}`);await page.getByTestId('area').waitFor();
  const phases=[],record=async op=>{await settle(page);const frame=`artifacts/browser-scroll-area-${style}-${mode}-styled-${scene}-${op}.png`;await page.screenshot({path:path.join(repo,frame)});phases.push({op,frame,state:await state(page)});};
  await record('initial');await page.getByTestId('move').click();await record('move');
  await page.locator('[data-slot=scroll-area-viewport]').focus();await record('focus');
  await page.keyboard.press('End');await page.waitForTimeout(300);await record('end');
  let s=await state(page);
  if(s.vertical){const b=s.vertical.box;await page.mouse.click(b.x+b.width/2,b.y+Math.min(35,b.height/3));}await record('track');
  s=await state(page);
  if(s.vertical){const t=s.vertical.thumb;await page.mouse.move(t.x+t.width/2,t.y+t.height/2);await page.mouse.down();await page.mouse.move(t.x+t.width/2,t.y+t.height/2+18,{steps:8});await page.mouse.up();}await record('drag');
  await page.getByTestId('shrink').click();await record('shrink');await page.getByTestId('grow').click();await record('grow');
  await page.getByTestId('resize').click();await record('resize');
  reports.push({style,mode,scene:'styled-'+scene,phases});await page.close();console.log(`${style} ${mode} ${scene}: captured`);
 }
 const paths=['upstream/base/scroll-area.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/scroll-area-style.tsx','reference/scroll-area-style.html','reference/generate-scroll-area.mjs','reference/capture-scroll-area-style.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts',
 'reference/vite.config.mjs','reference/cn.ts','reference/package.json','reference/package-lock.json','upstream/themes.ts','upstream/reference-globals.css','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf',
 ...['root/ScrollAreaRoot.mjs','viewport/ScrollAreaViewport.mjs','scrollbar/ScrollAreaScrollbar.mjs','thumb/ScrollAreaThumb.mjs','corner/ScrollAreaCorner.mjs','constants.mjs','utils/getOffset.mjs'].map(p=>'reference/node_modules/@base-ui/react/scroll-area/'+p),
 'reference/node_modules/@base-ui/react/utils/scrollEdges.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/scroll-area-style-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official scroll scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
