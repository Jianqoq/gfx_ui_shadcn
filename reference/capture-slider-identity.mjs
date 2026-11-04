// Independent live-property oracle: preserve signed-zero inputs through the browser bridge.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-slider.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const previous=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-projection-browser.json'),'utf8'));
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-identity-cases.json'),'utf8'));
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(r));});}
async function read(page){return page.evaluate(()=>{
 const slider=document.querySelector('[data-testid=slider]'),track=slider.querySelector('[data-slot=slider-track]'),range=slider.querySelector('[data-slot=slider-range]');
 const box=e=>{const b=e.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
 return {root:box(slider),control:box(track.parentElement),track:box(track),range:box(range),thumbs:[...slider.querySelectorAll('[data-slot=slider-thumb]')].map(t=>({box:box(t),positionPercent:t.style.getPropertyValue('--position'),visibility:getComputedStyle(t).visibility,now:Number(t.querySelector('input').getAttribute('aria-valuenow'))}))};
});}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:600,height:400}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4185/slider-projection.html?style=${style}&mode=${mode}&case=${spec.base}`);await page.waitForFunction(()=>typeof window.updateSliderProjection==='function');const phases=[];
  for(const patch of [{label:'initial',...spec.initial},...spec.changes]){
   const {label,...props}=patch;
   const negativeZero=await page.evaluate(p=>{window.updateSliderProjection(p);return p.value===undefined?null:(Array.isArray(p.value)?p.value:[p.value]).map(v=>Object.is(v,-0));},props);
   await settle(page);phases.push({op:label,negativeZero,state:await read(page)});
  }
  if(errors.length)throw Error(`${spec.name}: ${errors.join('; ')}`);reports.push({style,mode,name:spec.name,phases});await page.close();console.log(`${style}/${mode}/${spec.name}: captured`);
 }
 const paths=[...Object.keys(previous.sources),'tests/fixtures/slider-identity-cases.json','reference/capture-slider-identity.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/slider-identity-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
