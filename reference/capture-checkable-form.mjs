// Pinned official checkable roots and real HTML input/FormData behavior.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const previous=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/field-native-browser.json'),'utf8'));
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/checkable-form-cases.json'),'utf8'));
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4199,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(r));});}
async function read(page){return page.evaluate(()=>{
 const root=document.querySelector('[data-testid=control]'),input=document.querySelector('input[type=checkbox]');
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),
  root:{tag:root.tagName.toLowerCase(),checked:root.getAttribute('aria-checked'),disabled:root.getAttribute('aria-disabled')==='true',readOnly:root.getAttribute('aria-readonly')==='true',required:root.getAttribute('aria-required')==='true',opacity:Number(getComputedStyle(root).opacity)},
  input:{checked:input.checked,mixed:input.indeterminate,disabled:input.disabled,inputDisabled:input.matches(':disabled'),value:input.value,required:input.required,willValidate:input.willValidate,valueMissing:input.validity.valueMissing,valid:input.validity.valid},
  form:{entries:[...new FormData(document.getElementById('primary'))],valid:!input.willValidate||input.validity.valid},
 };
});}
const ops=[['initial',{}],['click',{}],['reset',{}],['space',{}],['readonly',{readOnly:true}],['click-readonly',{}],['editable',{readOnly:false}],['disabled',{disabled:true}],['click-disabled',{}],['enabled',{disabled:false}],['click-enabled',{}],['required',{required:true}],['value-change',{value:'active'}],['unchecked-change',{uncheckedValue:'idle'}],['reset-final',{}]];
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:400,height:240}}),errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:4199/checkable-form.html?style=${style}&mode=${mode}&case=${spec.name}`);
  await page.waitForFunction(()=>typeof window.updateCheckableForm==='function');const phases=[];
  for(const [op,patch] of ops){
   if(op.startsWith('click')){const box=await page.getByTestId('control').boundingBox();if(!box)throw Error('Control not visible');await page.mouse.click(box.x+box.width/2,box.y+box.height/2);}
   else if(op==='space'){if(!(await read(page)).root.disabled)await page.getByTestId('control').focus();await page.keyboard.press('Space');}
   else if(op.startsWith('reset'))await page.evaluate(()=>document.getElementById('primary').reset());
   else await page.evaluate(patch=>window.updateCheckableForm(patch),patch);
   await settle(page);phases.push({op,state:await read(page)});
  }
  if(errors.length)throw Error(`${style}/${mode}/${spec.name}: ${errors.join('; ')}`);
  reports.push({style,mode,name:spec.name,phases});await page.close();console.log(`${reports.length}/${cases.length*4} official checkable/form scenes`);
 }
 const paths=[...Object.keys(previous.sources),'upstream/base/checkbox.tsx','upstream/base/switch.tsx','reference/node_modules/@base-ui/react/checkbox/root/CheckboxRoot.js','reference/node_modules/@base-ui/react/switch/root/SwitchRoot.js','tests/fixtures/checkable-form-cases.json','reference/checkable-form.html','reference/checkable-form.tsx','reference/capture-checkable-form.mjs'];
 const sources=Object.fromEntries(await Promise.all([...new Set(paths)].map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/checkable-form-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official checkable/form scenes / ${reports.reduce((count,report)=>count+report.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
