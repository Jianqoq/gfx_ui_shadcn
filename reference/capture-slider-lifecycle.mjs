import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-slider.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..'),server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});let browser;
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-lifecycle-cases.json'),'utf8'));
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(r));});}
async function read(page){return page.evaluate(()=>{
 const root=document.querySelector('[data-testid=slider]'),track=root.querySelector('[data-slot=slider-track]'),range=root.querySelector('[data-slot=slider-range]');
 const box=e=>{const b=e.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
 return {root:box(root),control:box(track.parentElement),track:box(track),range:box(range),thumbs:[...root.querySelectorAll('[data-slot=slider-thumb]')].map(t=>({box:box(t),positionPercent:t.style.getPropertyValue('--position'),visibility:getComputedStyle(t).visibility,now:Number(t.querySelector('input').getAttribute('aria-valuenow'))}))};
});}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:600,height:400}}),errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto(`http://127.0.0.1:4185/slider-lifecycle.html?style=${style}&mode=${mode}&case=${spec.name}`);await page.waitForFunction(()=>typeof window.updateSliderLifecycle==='function');const phases=[];
  for(const change of [{label:'initial'},...spec.changes]){
   const {label,...props}=change;if(label!=='initial')await page.evaluate(p=>window.updateSliderLifecycle(p),props);
   await settle(page);let frame=null;
   if(['late-pair','mixed-zero'].includes(spec.name)&&label===spec.changes.at(-1).label){frame=`artifacts/browser-slider-lifecycle-${style}-${mode}-${spec.name}-${label}.png`;await page.screenshot({path:path.join(repo,frame)});}
   phases.push({op:label,frame,state:await read(page)});
  }
  if(errors.length)throw Error(`${spec.name}: ${errors.join('; ')}`);reports.push({style,mode,name:spec.name,phases});await page.close();console.log(`${style}/${mode}/${spec.name}: captured`);
 }
 const paths=['upstream/base/slider.tsx','upstream/styles/nova.css','upstream/styles/vega.css','tests/fixtures/slider-lifecycle-cases.json','reference/slider-lifecycle.html','reference/slider-lifecycle.tsx','reference/capture-slider-lifecycle.mjs','reference/generate-slider.mjs','reference/generate.mjs','reference/registry-base.mjs','reference/vite.config.mjs','reference/package-lock.json','reference/cn.ts','upstream/themes.ts','assets/Inter.ttf',...['root/SliderRoot.mjs','control/SliderControl.mjs','thumb/SliderThumb.mjs','indicator/SliderIndicator.mjs','track/SliderTrack.mjs'].map(p=>'reference/node_modules/@base-ui/react/slider/'+p)];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/slider-lifecycle-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');console.log(`${reports.length} source scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
