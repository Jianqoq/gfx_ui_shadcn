// Independent physical Root/input/Trigger/Portal scopes in the untouched official Select.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const previous=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/field-native-browser.json'),'utf8'));
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/select-fieldset-cases.json'),'utf8'));
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4203,strictPort:true}});let browser;
const ops=[['initial',{}],['outer-disabled',{outer:true}],['inner-disabled',{inner:true}],['empty',{value:null}],['own-disabled',{own:true}],['inner-enabled',{inner:false}],['own-enabled',{own:false}],['outer-enabled',{outer:false}],['selected',{value:'b'}],['read-only',{readOnly:true}],['required-off',{required:false}],['read-only-off',{readOnly:false}],['trigger-disabled',{triggerOwn:true}],['trigger-enabled',{triggerOwn:false}]];
async function read(page){return page.evaluate(()=>{
 const state=JSON.parse(document.querySelector('[data-testid=state]').textContent),trigger=document.querySelector('[data-testid=trigger]');
 const input=document.querySelector('input[aria-hidden=true]:not([type=checkbox])'),probe=document.querySelector('[data-testid=portal-probe]');
 return {state,input:{disabled:input.disabled,inputDisabled:input.matches(':disabled'),required:input.required,
  willValidate:input.willValidate,valueMissing:input.validity.valueMissing,valid:input.validity.valid},
 trigger:{bounds:(()=>{const b=trigger.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};})(),nativeDisabled:trigger.matches(':disabled'),tabIndex:trigger.tabIndex,ariaDisabled:trigger.getAttribute('aria-disabled')==='true',opacity:Number(getComputedStyle(trigger).opacity)},
 probe:probe?{inputDisabled:probe.nextElementSibling.matches(':disabled')}:null,
 form:{entries:[...new FormData(document.getElementById('primary'))],valid:document.getElementById('primary').checkValidity()}};
});}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:600,height:540}}),errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:4203/select-fieldset.html?style=${style}&mode=${mode}&case=${spec.name}`);
  await page.getByTestId('trigger').waitFor();await page.evaluate(()=>document.fonts.ready);if(spec.popup)await page.getByTestId('portal-probe').waitFor();const phases=[];
  for(const [op,patch] of ops){
   const value=op==='empty'?(spec.multiple?[]:null):op==='selected'?(spec.multiple?['b','a']:'b'):undefined;
   await page.evaluate(patch=>window.updateSelectFieldset(patch),value===undefined?patch:{...patch,value});
   await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
   phases.push({op,state:await read(page)});
   if(['invalid-trigger','span-body'].includes(spec.name)&&['initial','outer-disabled'].includes(op)){
    await fs.mkdir(path.join(repo,'artifacts'),{recursive:true});
    await page.screenshot({path:path.join(repo,`artifacts/browser-select-fieldset-${style}-${mode}-${spec.name}-${op}.png`),animations:'disabled'});
   }
  }
  if(errors.length)throw Error(`${style}/${mode}/${spec.name}: ${errors.join('; ')}`);
  reports.push({style,mode,name:spec.name,phases});await page.close();console.log(`${reports.length}/${cases.length*4} official Select/FieldSet scenes`);
 }
 const paths=[...Object.keys(previous.sources),'upstream/base/select.tsx','upstream/base/checkbox.tsx','reference/node_modules/@base-ui/react/select/root/SelectRoot.js','reference/node_modules/@base-ui/react/select/trigger/SelectTrigger.js','reference/node_modules/@base-ui/react/select/portal/SelectPortal.js','tests/fixtures/select-fieldset-cases.json','reference/select-fieldset.html','reference/select-fieldset.tsx','reference/capture-select-fieldset.mjs'];
 const sources=Object.fromEntries(await Promise.all([...new Set(paths)].map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/select-fieldset-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official Select/FieldSet scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
