// The pinned official controls and the browser supply the independent fieldset oracle.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const previous=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-field-browser.json'),'utf8'));
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4197,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(r));});}
async function read(page){return page.evaluate(()=>{
 const controls=[...document.querySelectorAll('[data-testid]')].filter(el=>/^(legend|body)-/.test(el.getAttribute('data-testid')));
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),
  form:{entries:[...new FormData(document.getElementById('primary'))],valid:controls.every(input=>!input.willValidate||input.validity.valid)},
  controls:controls.map(input=>({name:input.getAttribute('data-testid'),tag:input.tagName.toLowerCase(),disabled:input.disabled,effectiveDisabled:input.matches(':disabled'),willValidate:input.willValidate,valid:input.validity.valid,opacity:Number(getComputedStyle(input).opacity)})),
 };
});}
const operations=[['initial',{}],['fieldset-disabled',{fieldset:true}],['own-disabled',{own:true}],['fieldset-enabled',{fieldset:false}],['own-enabled',{own:false}],['outer-disabled',{outer:true}],['outer-enabled',{outer:false}],['own-disabled-reopened',{own:true}],['final-enabled',{own:false}]];
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const name of ['filled','empty']){
  const page=await browser.newPage({viewport:{width:600,height:900}}),errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:4197/field-native.html?style=${style}&mode=${mode}&case=${name}`);
  await page.waitForFunction(()=>typeof window.updateFieldNative==='function');const phases=[];
  for(const [op,patch] of operations){
   await page.evaluate(patch=>window.updateFieldNative(patch),patch);await settle(page);
   // Locator.click suppresses disabled targets. Real pointer input proves whether the
   // native button or a nonnative descendant receives an inherited-disabled click.
   for(const target of ['legend-button','body-button','span']){
    const box=await page.getByTestId(target).boundingBox();if(!box)throw Error(`Missing ${target}`);
    await page.mouse.click(box.x+box.width/2,box.y+box.height/2);
   }
   await settle(page);phases.push({op,state:await read(page)});
  }
  if(errors.length)throw Error(`${style}/${mode}/${name}: ${errors.join('; ')}`);
  reports.push({style,mode,name,phases});await page.close();console.log(`${style}/${mode}/${name}: captured`);
 }
 const paths=[...Object.keys(previous.sources),'upstream/base/input.tsx','upstream/base/textarea.tsx','upstream/base/button.tsx','reference/field-native.html','reference/field-native.tsx','reference/capture-field-native.mjs'];
 const sources=Object.fromEntries(await Promise.all([...new Set(paths)].map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/field-native-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official native-control scenes / ${reports.reduce((count,report)=>count+report.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
