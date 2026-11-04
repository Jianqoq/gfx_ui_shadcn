// Independent official Field/Slider and native HTML form focus oracle.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-slider.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-field-cases.json'),'utf8'));
const previous=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-form-browser.json'),'utf8'));
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4196,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(r));});}
async function read(page){return page.evaluate(()=>{
 const inputs=[...document.querySelectorAll('[data-slot=slider-thumb] input')],active=document.activeElement;
 const slider=document.querySelector('[data-testid=slider]'),label=document.querySelector('[data-testid=label]');
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),
  focused:inputs.includes(active)?{thumb:inputs.indexOf(active)}:active?.getAttribute('data-testid')??'body',
  root:{role:slider.getAttribute('role'),labelledBy:slider.getAttribute('aria-labelledby')},
  label:{explicit:label.hasAttribute('for'),controls:inputs.map(input=>[...input.labels].includes(label))},
  form:{entries:[...new FormData(document.getElementById('primary'))],valid:inputs.every(input=>!input.willValidate||input.validity.valid)},
  inputs:inputs.map(input=>({value:input.value,now:Number(input.getAttribute('aria-valuenow')),valueText:input.getAttribute('aria-valuetext'),disabled:input.disabled,effectiveDisabled:input.matches(':disabled'),willValidate:input.willValidate,valid:input.validity.valid})),
 };
});}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:600,height:400}}),errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:4196/slider-field.html?style=${style}&mode=${mode}&case=${spec.name}`);
  await page.waitForFunction(()=>typeof window.updateSliderField==='function');const phases=[];
  for(const op of ['initial','label','submit','relabel','disabled','label-disabled','enabled','label-enabled','no-validate-submit']){
   if(op.startsWith('label')){
    // Locator.click refuses labels whose associated input is disabled. Physical
    // pointer input must still exercise the browser's disabled-label behavior.
    const box=await page.getByTestId('label-text').boundingBox();
    if(!box)throw Error('The real label text is not visible');
    await page.mouse.click(box.x+box.width/2,box.y+box.height/2);
   }
   else if(op==='submit')await page.getByTestId('submit').click();
   else if(op==='relabel')await page.evaluate(()=>window.updateSliderField({label:'Budget'}));
   else if(op==='disabled'||op==='enabled')await page.evaluate(disabled=>window.updateSliderField({disabled}),op==='disabled');
   else if(op==='no-validate-submit'){await page.evaluate(()=>window.updateSliderField({noValidate:true}));await settle(page);await page.getByTestId('submit').click();}
   await settle(page);
   const frame=mode==='light'&&['range-wrapped','invalid-direct'].includes(spec.name)&&['label','submit'].includes(op)?`artifacts/browser-slider-field-${style}-${mode}-${spec.name}-${op}.png`:null;
   if(frame)await page.screenshot({path:path.join(repo,frame)});
   phases.push({op,frame,state:await read(page)});
  }
  if(errors.length)throw Error(`${style}/${mode}/${spec.name}: ${errors.join('; ')}`);
  reports.push({style,mode,name:spec.name,phases});await page.close();console.log(`${style}/${mode}/${spec.name}: captured`);
 }
 const paths=[...Object.keys(previous.sources),'upstream/base/field.tsx','upstream/base/label.tsx','upstream/base/separator.tsx','tests/fixtures/slider-field-cases.json','reference/slider-field.html','reference/slider-field.tsx','reference/capture-slider-field.mjs'];
 const sources=Object.fromEntries(await Promise.all([...new Set(paths)].map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/slider-field-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official Field/form scenes / ${reports.reduce((count,report)=>count+report.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
