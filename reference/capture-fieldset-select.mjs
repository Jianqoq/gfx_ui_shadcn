// Independent pinned official NativeSelect and HTML FieldSet semantics.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const previous=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/field-native-browser.json'),'utf8'));
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/fieldset-select-cases.json'),'utf8'));
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4198,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(r));});}
async function read(page){return page.evaluate(()=>{
 const controls=[...document.querySelectorAll('select')];
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),
  form:{entries:[...new FormData(document.getElementById('primary'))],valid:controls.every(input=>!input.willValidate||input.validity.valid)},
  controls:controls.map(input=>({box:(()=>{const b=input.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};})(),name:input.name,value:input.value,index:input.selectedIndex,values:[...input.selectedOptions].map(o=>o.value),disabled:input.disabled,effectiveDisabled:input.matches(':disabled'),willValidate:input.willValidate,valueMissing:input.validity.valueMissing,valid:input.validity.valid,opacity:Number(getComputedStyle(input.parentElement).opacity)})),
 };
});}
const ops=[
 ['initial',{}],['inner-disabled',{inner:true}],['clear-disabled',{index:-1}],['own-disabled',{own:true}],
 ['inner-enabled',{inner:false}],['own-enabled',{own:false}],['restore',{index:2}],['outer-disabled',{outer:true}],
 ['disabled-option',{index:3}],['outer-enabled',{outer:false}],['placeholder',{index:0}],['inner-disabled-placeholder',{inner:true}],['reset',{reset:true}],
];
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:600,height:600}}),errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:4198/fieldset-select.html?style=${style}&mode=${mode}&case=${spec.name}`);
  await page.waitForFunction(()=>typeof window.updateFieldsetSelect==='function');const phases=[];
  for(const [op,patch] of ops){
   await page.evaluate(patch=>{
    if('index' in patch)document.querySelectorAll('select').forEach(select=>select.selectedIndex=patch.index);
    else if('reset' in patch)document.getElementById('primary').reset();
    else window.updateFieldsetSelect(patch);
   },patch);await settle(page);
   const frame=spec.name==='single-selected'&&['initial','inner-disabled','outer-disabled'].includes(op)?`artifacts/browser-fieldset-select-${style}-${mode}-${spec.name}-${op}.png`:null;
   if(frame)await page.screenshot({path:path.join(repo,frame)});
   phases.push({op,frame,state:await read(page)});
  }
  if(errors.length)throw Error(`${style}/${mode}/${spec.name}: ${errors.join('; ')}`);
  reports.push({style,mode,name:spec.name,phases});await page.close();console.log(`${style}/${mode}/${spec.name}: captured`);
 }
 const paths=[...Object.keys(previous.sources),'upstream/base/native-select.tsx','tests/fixtures/fieldset-select-cases.json','reference/fieldset-select.html','reference/fieldset-select.tsx','reference/capture-fieldset-select.mjs'];
 const sources=Object.fromEntries(await Promise.all([...new Set(paths)].map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/fieldset-select-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official NativeSelect/FieldSet scenes / ${reports.reduce((count,report)=>count+report.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
