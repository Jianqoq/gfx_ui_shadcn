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
 const focused=document.activeElement?.getAttribute('data-testid')??null;
 const controls=['target','embedded','after','bound'].map(name=>{const input=document.querySelector(`[data-testid="${name}"]`);input.focus();const focusable=document.activeElement===input;input.blur();return {name,disabled:input.matches(':disabled'),focusable};});
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),focused,controls};
});}
async function click(page,name){const box=await page.getByTestId(name).boundingBox();if(!box)throw Error(`Missing ${name}`);await page.mouse.click(box.x+box.width/2,box.y+box.height/2);await settle(page);}
const operations=[['initial',{}],['data-disabled',{data:true}],['own-disabled',{own:true}],['data-enabled',{data:false}],['own-enabled',{own:false}],['outer-disabled',{outer:true}],['data-disabled-in-fieldset',{data:true}],['outer-enabled',{outer:false}],['restored',{data:false}]];
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const name of ['direct','content','wrapped']){
  const page=await browser.newPage({viewport:{width:600,height:600}}),errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:4197/field-label.html?style=${style}&mode=${mode}&case=${name}`);await page.waitForFunction(()=>typeof window.updateFieldLabel==='function');const phases=[];
  for(const [op,patch] of operations){
   await page.evaluate(patch=>window.updateFieldLabel(patch),patch);await settle(page);
   await click(page,'caption');const captionFocus=await page.evaluate(()=>document.activeElement?.getAttribute('data-testid')??null);
   await click(page,'embedded');phases.push({op,captionFocus,state:await read(page)});
  }
  await page.evaluate(()=>window.updateFieldLabel({data:true}));await settle(page);await click(page,'target');await page.keyboard.press('Tab');
  if(!await page.getByTestId('embedded').evaluate(el=>el===document.activeElement))throw Error('Field metadata removed embedded control from Tab traversal');
  await page.keyboard.press('Enter');await page.mouse.move(580,580);await settle(page);
  const frame=`artifacts/browser-field-label-${style}-${mode}-${name}.png`;await fs.mkdir(path.join(repo,'artifacts'),{recursive:true});await page.screenshot({path:path.join(repo,frame)});
  const labelBox=await page.getByTestId('label').boundingBox();
  const keyboard={state:await read(page),frame,labelBox,frameSha256:createHash('sha256').update(await fs.readFile(path.join(repo,frame))).digest('hex')};
  if(errors.length)throw Error(errors.join('; '));reports.push({style,mode,name,phases,keyboard});await page.close();console.log(`${style}/${mode}/${name}: captured`);
 }
 const paths=[...Object.keys(previous.sources),'upstream/base/field.tsx','upstream/base/label.tsx','reference/field-label.html','reference/field-label.tsx','reference/capture-field-label.mjs'];
 const sources=Object.fromEntries(await Promise.all([...new Set(paths)].map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/field-label-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official FieldLabel scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
