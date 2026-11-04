// Real HTML radio grouping and first-legend inheritance using untouched pinned official wrappers.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const previous=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/field-native-browser.json'),'utf8'));
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/radio-fieldset-cases.json'),'utf8'));
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4201,strictPort:true}});let browser;
const ops=[['initial',{}],['outer-disabled',{outer:true}],['inner-disabled',{inner:true}],['select-a',{value:'a'}],['own-a-disabled',{ownA:true}],['select-b',{value:'b'}],['group-disabled',{group:true}],['outer-enabled',{outer:false}],['group-enabled',{group:false}],['inner-enabled',{inner:false}],['own-a-enabled',{ownA:false}],['clear',{value:null}],['read-only',{readOnly:true}],['optional',{required:false}],['select-c',{value:'c'}]];
async function read(page){return page.evaluate(()=>{
 const state=JSON.parse(document.querySelector('[data-testid=state]').textContent);
 const controls=['a','b','c'].map(value=>{const root=document.querySelector(`[data-testid=radio-${value}]`),input=root.nextElementSibling;return {value,checked:root.getAttribute('aria-checked')==='true',disabled:root.getAttribute('aria-disabled')==='true',nativeDisabled:root.matches(':disabled'),opacity:Number(getComputedStyle(root).opacity),input:{checked:input.checked,disabled:input.disabled,inputDisabled:input.matches(':disabled'),required:input.required,readOnly:input.readOnly,willValidate:input.willValidate,valueMissing:input.validity.valueMissing,valid:input.validity.valid}};});
 return {state,controls,events:state.events,form:{entries:[...new FormData(document.getElementById('primary'))],valid:document.getElementById('primary').checkValidity()}};
});}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:400,height:300}}),errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:4201/radio-fieldset.html?style=${style}&mode=${mode}&case=${spec.name}`);
  await page.waitForFunction(()=>typeof window.updateRadioFieldset==='function');await page.evaluate(()=>document.fonts.ready);const phases=[];
  const actions=spec.callback?[['initial',{}],['click-a',{}],['click-b',{}]]:ops;
  for(const [op,patch] of actions){
   if(op.startsWith('click-')){const box=await page.getByTestId(`radio-${op.slice(6)}`).boundingBox();if(!box)throw Error('Missing visible source radio');await page.mouse.click(box.x+box.width/2,box.y+box.height/2);}
   else await page.evaluate(patch=>window.updateRadioFieldset(patch),patch);
   await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
   phases.push({op,state:await read(page)});
   if(['span-split','button-body'].includes(spec.name)&&['initial','outer-disabled'].includes(op)){
    await fs.mkdir(path.join(repo,'artifacts'),{recursive:true});
    await page.screenshot({path:path.join(repo,`artifacts/browser-radio-fieldset-${style}-${mode}-${spec.name}-${op}.png`),animations:'disabled'});
   }
  }
  if(errors.length)throw Error(`${style}/${mode}/${spec.name}: ${errors.join('; ')}`);
  reports.push({style,mode,name:spec.name,kind:spec.callback?'callback':'scope',phases});await page.close();console.log(`${reports.length}/${cases.length*4} official Radio/FieldSet scenes`);
 }
 const paths=[...Object.keys(previous.sources),'upstream/base/radio-group.tsx','reference/node_modules/@base-ui/react/radio/root/RadioRoot.js','reference/node_modules/@base-ui/react/radio-group/RadioGroup.js','tests/fixtures/radio-fieldset-cases.json','reference/radio-fieldset.html','reference/radio-fieldset.tsx','reference/capture-radio-fieldset.mjs'];
 const sources=Object.fromEntries(await Promise.all([...new Set(paths)].map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/radio-fieldset-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official Radio/FieldSet scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
