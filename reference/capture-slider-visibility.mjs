import fs from 'node:fs/promises';import path from 'node:path';import {createHash} from 'node:crypto';
import './generate-slider.mjs';import {createServer} from 'vite';import {chromium} from 'playwright-core';
const repo=path.resolve(import.meta.dirname,'..');
const server=await createServer({root:import.meta.dirname,configFile:path.join(import.meta.dirname,'vite.config.mjs'),server:{host:'127.0.0.1',port:4263,strictPort:true}});
let browser;
try{
 await server.listen();browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const name of ['root-hidden','ancestor-hidden','zero-width']){
  const page=await browser.newPage({viewport:{width:600,height:400}});
  await page.goto('http://127.0.0.1:4263/slider-visibility.html?'+new URLSearchParams({style,mode,case:name}));
  await page.waitForFunction(()=>typeof window.visibilityPatch==='function');
  const phases=[];
  for(const [op,patch] of [['initial',null],['shown',{shown:true}],['changed',{changed:true}],['hidden-again',{shown:false}],['shown-again',{shown:true}]]){
   if(patch)await page.evaluate(p=>window.visibilityPatch(p),patch);
   await page.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<16;i++)await new Promise(r=>requestAnimationFrame(r));});
   const state=await page.evaluate(()=>{
    const root=document.querySelector('[data-testid=slider]'),control=root.querySelector('[data-slot=slider-track]').parentElement;
    const box=e=>{const b=e.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
    return {root:box(root),control:box(control),events:window.visibilityEvents(),thumbs:[...root.querySelectorAll('[data-slot=slider-thumb]')].map(t=>({
     box:box(t),visibility:getComputedStyle(t).visibility,position:t.style.getPropertyValue('--position'),now:t.querySelector('input').getAttribute('aria-valuenow'),
    }))};
   });
   phases.push({op,state});
  }
  reports.push({style,mode,name,phases});await page.close();
 }
 const files=['upstream/base/slider.tsx','reference/slider-visibility.html','reference/slider-visibility.tsx','reference/capture-slider-visibility.mjs',
 'reference/package-lock.json','reference/node_modules/@base-ui/react/slider/thumb/SliderThumb.mjs','reference/node_modules/@base-ui/react/slider/root/SliderRoot.mjs'];
 const sources=Object.fromEntries(await Promise.all(files.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/slider-visibility-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 for(const r of reports){const p=r.phases[1];console.log([r.style,r.mode,r.name].join('/')+': '+p.state.thumbs.map(t=>t.visibility+' '+t.position).join(', '));}
}finally{await browser?.close();await server.close();}
