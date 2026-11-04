import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-slider.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..'),server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),optimizeDeps:{include:['@base-ui/react/slider','@base-ui/react/direction-provider']}});let browser;
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-cases.json'),'utf8'));
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(r));});}
async function state(page){return page.evaluate(()=>{
 const root=document.querySelector('[data-slot=slider]'),track=root.querySelector('[data-slot=slider-track]'),control=track.parentElement,range=root.querySelector('[data-slot=slider-range]');
 const box=e=>{const b=e.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
 const paint=e=>{const s=getComputedStyle(e);return {background:s.backgroundColor,border:s.borderTopColor,borderWidth:s.borderTopWidth,radius:s.borderTopLeftRadius,opacity:s.opacity,shadow:s.boxShadow,visibility:s.visibility};};
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),root:box(root),control:box(control),track:{box:box(track),paint:paint(track)},range:{box:box(range),paint:paint(range)},orientation:root.hasAttribute('data-vertical')?'vertical':'horizontal',disabled:root.hasAttribute('data-disabled'),dragging:root.hasAttribute('data-dragging'),thumbs:[...root.querySelectorAll('[data-slot=slider-thumb]')].map(e=>{const i=e.querySelector('input');return {box:box(e),paint:paint(e),index:Number(e.dataset.index),value:Number(i.value),now:Number(i.getAttribute('aria-valuenow')),text:i.getAttribute('aria-valuetext'),min:i.min,max:i.max,step:i.step,name:i.name,disabled:i.disabled,focused:document.activeElement===i,focusVisible:i.matches(':focus-visible'),tabIndex:i.tabIndex};}),entries:[...new FormData(document.querySelector('form'))]};
});}
async function point(page,fraction){return page.locator('[data-slot=slider-track]').evaluate((e,f)=>{const c=e.parentElement.getBoundingClientRect(),vertical=e.hasAttribute('data-vertical');return {x:vertical?c.x+c.width/2:c.x+c.width*f,y:vertical?c.y+c.height*(1-f):c.y+c.height/2};},fraction);}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:600,height:400}}),errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto(`http://127.0.0.1:4185/slider.html?style=${style}&mode=${mode}&case=${spec.name}`);await page.getByTestId('slider').waitFor();const phases=[];
  for(const op of ['initial','right','large-up','end','home-last','track','drag','context','css','resize','disabled','blocked-track','external','reset']){
   const inputs=page.locator('[data-slot=slider-thumb] input');
   if(['right','large-up','end','home-last'].includes(op)&&await inputs.count()&&!spec.disabled){const input=op==='home-last'?inputs.last():inputs.first();await input.focus();await input.press(op==='right'?'ArrowRight':op==='large-up'?'Shift+ArrowUp':op==='end'?'End':'Home');}
   else if(op==='track'||op==='blocked-track'){const p=await point(page,op==='track'?0.6:0.2);await page.mouse.click(p.x,p.y);}
   else if(op==='drag'&&await inputs.count()&&!spec.disabled){const b=await page.locator('[data-slot=slider-thumb]').first().boundingBox(),p=await point(page,0.9);await page.mouse.move(b.x+b.width/2,b.y+b.height/2);await page.mouse.down();await page.mouse.move(p.x,p.y,{steps:5});await page.mouse.up();}
   else if(['context','css','resize','disabled','external','reset'].includes(op))await page.getByTestId(op==='disabled'?'disable':op).click();
   await settle(page);const frame=`artifacts/browser-slider-${style}-${mode}-${spec.name}-${op}.png`;await page.screenshot({path:path.join(repo,frame)});phases.push({op,frame,state:await state(page)});
  }
  if(errors.length)throw Error(`${spec.name}: ${errors.join('; ')}`);reports.push({style,mode,name:spec.name,phases});await page.close();console.log(`${style} ${mode} ${spec.name}: captured`);
 }
 const paths=['upstream/base/slider.tsx','upstream/styles/nova.css','upstream/styles/vega.css','tests/fixtures/slider-cases.json','reference/slider.tsx','reference/slider.html','reference/generate-slider.mjs','reference/capture-slider.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts','reference/vite.config.mjs','reference/cn.ts','reference/package.json','reference/package-lock.json','upstream/themes.ts','upstream/reference-globals.css','upstream/build/shadcn-tailwind-4.23.0.css','assets/Inter.ttf',...['root/SliderRoot.mjs','control/SliderControl.mjs','thumb/SliderThumb.mjs','track/SliderTrack.mjs','indicator/SliderIndicator.mjs','utils/resolveThumbCollision.mjs','utils/getPushedThumbValues.mjs','utils/getSliderValue.mjs','utils/roundValueToStep.mjs','utils/validateMinimumDistance.mjs'].map(p=>'reference/node_modules/@base-ui/react/slider/'+p),'reference/node_modules/@base-ui/react/direction-provider/DirectionProvider.mjs','reference/node_modules/@base-ui/react/internals/direction-context/DirectionContext.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/slider-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');console.log(`${reports.length} official slider scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
