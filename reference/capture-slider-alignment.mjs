import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-slider.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{host:'127.0.0.1',port:4261,strictPort:true}});
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-alignment-cases.json'),'utf8'));
let browser;
async function settle(page){
 await page.evaluate(async()=>{
  await document.fonts.ready;
  await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
  await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));
  await new Promise(r=>requestAnimationFrame(r));
 });
}
async function point(page,at){
 return page.evaluate(at=>{
  const root=document.querySelector('[data-testid=slider]');
  const el=at.part.startsWith('thumb:')?root.querySelectorAll('[data-slot=slider-thumb]')[Number(at.part.split(':')[1])]:root.querySelector('[data-slot=slider-track]').parentElement;
  const b=el.getBoundingClientRect(),offset=at.offset??[0,0];
  return [b.x+b.width*at.fraction[0]+offset[0],b.y+b.height*at.fraction[1]+offset[1]];
 },at);
}
async function read(page){
 return page.evaluate(()=>{
  const root=document.querySelector('[data-testid=slider]'),track=root.querySelector('[data-slot=slider-track]'),range=root.querySelector('[data-slot=slider-range]');
  const box=e=>{const b=e.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
  return {...window.__sliderAlignmentState(),root:box(root),control:box(track.parentElement),track:box(track),range:box(range),
   range_visible:getComputedStyle(range).visibility!=='hidden',
   range_css:{vertical:range.style.bottom!=='',start:range.style.getPropertyValue('--start-position'),
    size:range.style.getPropertyValue('--relative-size'),bottom:getComputedStyle(range).bottom,height:getComputedStyle(range).height},

   entries:[...new FormData(document.querySelector('[data-testid=form]')).entries()],
   thumbs:[...root.querySelectorAll('[data-slot=slider-thumb]')].map(t=>{
    const input=t.querySelector('input'),now=input.getAttribute('aria-valuenow');
    return {box:box(t),now:now===null?null:Number(now),text:input.getAttribute('aria-valuetext'),value:input.value,
     visibility:getComputedStyle(t).visibility,disabled:input.disabled,focused:document.activeElement===input};
   })};
 });
}
try{
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:600,height:400}}),errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  await page.goto('http://127.0.0.1:4261/slider-alignment.html?'+new URLSearchParams({style,mode,case:spec.name}));
  await page.waitForFunction(()=>typeof window.__sliderAlignmentPatch==='function');
  await page.mouse.move(580,380);await settle(page);
  await page.evaluate(()=>document.querySelector('[data-testid=slider] input:not(:disabled)')?.focus({focusVisible:true}));
  const phases=[];
  for(const op of [{label:'initial'},...spec.changes]){
   if(op.patch)await page.evaluate(p=>window.__sliderAlignmentPatch(p),op.patch);
   else if(op.action==='down'){const p=await point(page,op.at);await page.mouse.move(...p);await page.mouse.down();}
   else if(op.action==='move'){const p=await point(page,op.at);await page.mouse.move(...p);}
   else if(op.action==='up')await page.mouse.up();
   else if(op.action==='key')await page.keyboard.press(op.key);
   await settle(page);
   const frame='artifacts/browser-slider-alignment-'+[style,mode,spec.name,op.label].join('-')+'.png';
   await page.screenshot({path:path.join(repo,frame)});
   phases.push({op:op.label,frame,state:await read(page)});
  }
  if(errors.length)throw Error(spec.name+': '+errors.join('; '));
  reports.push({style,mode,name:spec.name,phases});await page.close();
  console.log(style+'/'+mode+'/'+spec.name+': captured');
 }
 const paths=['upstream/base/slider.tsx','upstream/styles/nova.css','upstream/styles/vega.css','tests/fixtures/slider-alignment-cases.json',
 'reference/slider-alignment.html','reference/slider-alignment.tsx','reference/capture-slider-alignment.mjs','reference/generate-slider.mjs',
 'reference/generate.mjs','reference/registry-base.mjs','reference/vite.config.mjs','reference/package-lock.json','reference/cn.ts','upstream/themes.ts','assets/Inter.ttf',
 ...['root/SliderRoot.mjs','control/SliderControl.mjs','thumb/SliderThumb.mjs','indicator/SliderIndicator.mjs','track/SliderTrack.mjs'].map(p=>'reference/node_modules/@base-ui/react/slider/'+p),
 'reference/node_modules/@base-ui/utils/useValueAsRef.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/slider-alignment-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(reports.length+' source scenes / '+reports.reduce((n,r)=>n+r.phases.length,0)+' states');
}finally{await browser?.close();await server.close();}
