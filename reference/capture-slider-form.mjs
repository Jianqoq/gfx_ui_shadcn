import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-slider.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-form-cases.json'),'utf8'));
const previous=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-window-browser.json'),'utf8'));
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(r));});}
async function read(page){return page.evaluate(()=>({
 ...JSON.parse(document.querySelector('[data-testid=state]').textContent),
 forms:Object.fromEntries(['primary','other'].map(id=>{const f=document.getElementById(id);return [id,{entries:[...new FormData(f)],valid:f.checkValidity()}];})),
 inputs:[...document.querySelectorAll('[data-slot=slider-thumb] input')].map(i=>({value:i.value,now:Number(i.getAttribute('aria-valuenow')),defaultValue:i.defaultValue,name:i.name,owner:i.form?.id??null,disabled:i.disabled,willValidate:i.willValidate,valid:i.validity.valid})),
}));}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:600,height:400}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4185/slider-form.html?style=${style}&case=${spec.name}`);await page.waitForFunction(()=>typeof window.updateSliderForm==='function');const phases=[];
  for(const op of ['initial','right','reset','rename','disabled','reset-disabled','enabled','other','reset-other','primary','step-update']){
   const inputs=page.locator('[data-slot=slider-thumb] input');
   if(op==='right'&&await inputs.count()&&!spec.disabled){await inputs.first().focus();await inputs.first().press('ArrowRight');}
   else if(op.startsWith('reset'))await page.getByTestId('native-reset').click();
   else if(op==='rename')await page.evaluate(()=>window.updateSliderForm({name:'renamed'}));
   else if(op==='disabled'||op==='enabled')await page.evaluate(disabled=>window.updateSliderForm({disabled}),op==='disabled');
   else if(op==='other'||op==='primary')await page.evaluate(form=>window.updateSliderForm({form}),op);
   else if(op==='step-update')await page.evaluate(step=>window.updateSliderForm({step}),(spec.step??1)*2);
   await settle(page);
   const frame=spec.name==='array'&&['initial','reset'].includes(op)?`artifacts/browser-slider-form-${style}-${spec.name}-${op}.png`:null;
   if(frame)await page.screenshot({path:path.join(repo,frame)});
   phases.push({op,frame,state:await read(page)});
  }
  if(errors.length)throw Error(`${spec.name}: ${errors.join('; ')}`);reports.push({style,mode:'light',name:spec.name,phases});await page.close();console.log(`${style}/${spec.name}: captured`);
 }
 const paths=[...Object.keys(previous.sources),'tests/fixtures/slider-form-cases.json','reference/slider-form.html','reference/slider-form.tsx','reference/capture-slider-form.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/slider-form-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official form scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
