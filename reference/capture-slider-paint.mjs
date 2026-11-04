import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-slider.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..'),server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});let browser;
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-paint-cases.json'),'utf8'));
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(r));});}
async function read(page){return page.evaluate(()=>{
 const root=document.querySelector('[data-testid=slider]'),track=root.querySelector('[data-slot=slider-track]'),control=track.parentElement,thumbs=[...root.querySelectorAll('[data-slot=slider-thumb]')];
 const box=e=>{const b=e.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
 return {control:{box:box(control),opacity:getComputedStyle(control).opacity},active:document.activeElement?.getAttribute('data-testid')??null,
 thumbs:thumbs.map(t=>{const s=getComputedStyle(t),i=t.querySelector('input'),b=t.getBoundingClientRect(),top=document.elementFromPoint(b.x+b.width/2,b.y+b.height/2)?.closest('[data-slot=slider-thumb]');
  return {box:box(t),now:Number(i.getAttribute('aria-valuenow')),focused:i===document.activeElement,focusVisible:t.matches(':focus-visible'),inputFocusVisible:i.matches(':focus-visible'),hover:t.matches(':hover'),active:t.matches(':active'),zIndex:s.zIndex,top:top?thumbs.indexOf(top):null,
   color:s.backgroundColor,border:s.borderTopColor,borderWidth:s.borderTopWidth,shadow:s.boxShadow,opacity:s.opacity,transition:s.transition,after:{content:getComputedStyle(t,'::after').content,inset:getComputedStyle(t,'::after').inset}};})};
});}
async function point(page,kind){return page.evaluate(kind=>{const root=document.querySelector('[data-testid=slider]'),t=root.querySelector('[data-slot=slider-thumb]'),track=root.querySelector('[data-slot=slider-track]'),b=t.getBoundingClientRect(),c=track.parentElement.getBoundingClientRect();return kind==='outer'?{x:b.x-4,y:b.y+b.height/2}:kind==='first'?{x:b.x+b.width/2,y:b.y+b.height/2}:{x:c.x+c.width*(kind==='drag'?0.6:0.3),y:c.y+c.height/2};},kind);}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:600,height:400}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4185/slider-paint.html?style=${style}&mode=${mode}&case=${spec.name}`);await page.waitForFunction(()=>typeof window.setSliderPaintDisabled==='function');await page.mouse.move(580,380);const phases=[];
  for(const op of ['initial','hover-first','hover-outer','press-outer','release-outer','leave','tab-first','press-focused','release-focused','arrow','tab-next','blur','focus-last','press-center','release-center','track-down','drag','release','disable','enable']){
   const inputs=page.locator('[data-slot=slider-thumb] input');
   if(op==='hover-first'||op==='hover-outer'){const p=await point(page,op==='hover-first'?'first':'outer');await page.mouse.move(p.x,p.y);}
   else if(op==='leave')await page.mouse.move(580,380);
   else if(op==='tab-first'){await page.getByTestId('before').focus();await page.keyboard.press('Tab');}
   else if(op==='arrow')await page.keyboard.press('ArrowRight');
   else if(op==='tab-next'&&!spec.disabled)await page.keyboard.press('Tab');
   else if(op==='blur')await page.getByTestId('after').focus();
   else if(op==='focus-last'&&!spec.disabled)await inputs.last().focus();
   else if(op==='press-center'||op==='track-down'||op==='press-outer'||op==='press-focused'){const p=await point(page,op==='press-outer'?'outer':op==='track-down'?'track':'first');await page.mouse.move(p.x,p.y);await page.mouse.down();}
   else if(op==='drag'){const p=await point(page,'drag');await page.mouse.move(p.x,p.y);}
   else if(op==='release-center'||op==='release'||op==='release-outer'||op==='release-focused')await page.mouse.up();
   else if(op==='disable'||op==='enable')await page.evaluate(disabled=>window.setSliderPaintDisabled(disabled),op==='disable');
   await settle(page);let frame=null;
   if(['range','overlap'].includes(spec.name)&&['hover-outer','tab-first','focus-last','press-center'].includes(op)){frame=`artifacts/browser-slider-paint-${style}-${mode}-${spec.name}-${op}.png`;await page.screenshot({path:path.join(repo,frame)});}
   phases.push({op,frame,state:await read(page)});
  }
  if(errors.length)throw Error(`${spec.name}: ${errors.join('; ')}`);reports.push({style,mode,name:spec.name,phases});await page.close();console.log(`${style}/${mode}/${spec.name}: captured`);
 }
 const paths=['upstream/base/slider.tsx','upstream/base/button.tsx','upstream/reference-globals.css','upstream/build/base-registry.ts','upstream/build/create-style-map.ts','upstream/build/transform-style-map.ts','upstream/build/shadcn-tailwind-4.23.0.css','upstream/styles/nova.css','upstream/styles/vega.css','upstream/themes.ts','assets/Inter.ttf','tests/fixtures/slider-paint-cases.json','reference/slider-paint.html','reference/slider-paint.tsx','reference/capture-slider-paint.mjs','reference/generate-slider.mjs','reference/generate.mjs','reference/registry-base.mjs','reference/vite.config.mjs','reference/package-lock.json','reference/cn.ts',...['root/SliderRoot.mjs','control/SliderControl.mjs','thumb/SliderThumb.mjs','indicator/SliderIndicator.mjs','track/SliderTrack.mjs'].map(p=>'reference/node_modules/@base-ui/react/slider/'+p)];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/slider-paint-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official paint scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
