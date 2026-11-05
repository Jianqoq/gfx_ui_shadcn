import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const previous=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/field-native-browser.json'),'utf8'));
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4197,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));});}
async function read(page){return page.evaluate(()=>{
 const controls=['input','button','span','bound-input','nested-input','nested-button'].map(name=>{
  const input=document.querySelector(`[data-testid="${name}"]`); input.focus();const focusable=document.activeElement===input;input.blur();
  return {name,disabled:input.matches(':disabled'),focusable};
 });
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),controls};
});}
const operations=[['initial',{}],['data-disabled',{data:true}],['own-disabled',{own:true}],['data-enabled',{data:false}],['own-enabled',{own:false}],['outer-disabled',{outer:true}],['data-disabled-in-fieldset',{data:true}],['outer-enabled',{outer:false}],['restored',{data:false}]];
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark']){
  const page=await browser.newPage({viewport:{width:600,height:600}}),errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:4197/field-metadata.html?style=${style}&mode=${mode}`);await page.waitForFunction(()=>typeof window.updateFieldMetadata==='function');const phases=[];
  for(const [op,patch] of operations){
   await page.evaluate(patch=>window.updateFieldMetadata(patch),patch);await settle(page);
   for(const name of ['button','span','nested-button']){const box=await page.getByTestId(name).boundingBox();if(!box)throw Error(`Missing ${name}`);await page.mouse.click(box.x+box.width/2,box.y+box.height/2);}
   await settle(page);phases.push({op,state:await read(page)});
  }
  await page.evaluate(()=>window.updateFieldMetadata({data:true}));await settle(page);
  await page.getByTestId('input').click();await page.keyboard.press('Tab');
  if(!await page.getByTestId('button').evaluate(el=>el===document.activeElement))throw Error('data-disabled wrongly removed button from Tab traversal');
  await page.keyboard.press('Enter');await settle(page);const keyboard={focus:'button',state:await read(page)};
  if(errors.length)throw Error(errors.join('; '));reports.push({style,mode,name:'default',phases,keyboard});await page.close();console.log(`${style}/${mode}: captured`);
 }
 const paths=[...Object.keys(previous.sources),'upstream/base/field.tsx','reference/field-metadata.html','reference/field-metadata.tsx','reference/capture-field-metadata.mjs'];
 const sources=Object.fromEntries(await Promise.all([...new Set(paths)].map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/field-metadata-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official Field scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
