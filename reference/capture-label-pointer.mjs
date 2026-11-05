import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const previous=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/portal-fieldset-browser.json'),'utf8'));
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4197,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));});}
async function read(page){return page.evaluate(()=>{
 const focused=document.activeElement?.getAttribute('data-testid')??null;
 const controls=['target','plain','override','portal','peer-input','peer'].map(name=>{const input=document.querySelector(`[data-testid="${name}"]`);input.focus();const focusable=document.activeElement===input;input.blur();return {name,disabled:input.matches(':disabled'),focusable};});
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),focused,controls};
});}
async function click(page,name){const box=await page.getByTestId(name).boundingBox();if(!box)throw Error(`Missing ${name}`);await page.mouse.click(box.x+box.width/2,box.y+box.height/2);await settle(page);}
async function cursors(page){const readings=[];for(const name of ['caption','plain','override','peer-caption','peer']){const box=await page.getByTestId(name).boundingBox();if(!box)throw Error(`Missing cursor target ${name}`);const x=box.x+box.width/2,y=box.y+box.height/2;await page.mouse.move(x,y);const css=await page.evaluate(({x,y})=>getComputedStyle(document.elementFromPoint(x,y)).cursor,{x,y});const cursor={auto:'Default',default:'Default',crosshair:'Crosshair','not-allowed':'NotAllowed'}[css];if(!cursor)throw Error(`Unexpected source cursor ${css}`);readings.push({name,cursor});}return readings;}
async function stationary(page){const box=await page.getByTestId('peer-caption').boundingBox(),x=box.x+box.width/2,y=box.y+box.height/2;await page.mouse.move(x,y);const readings=[];for(const peer of [false,true,false]){await page.evaluate(peer=>window.updateLabelPointer({peer}),peer);await settle(page);const cursor=await page.evaluate(({x,y})=>getComputedStyle(document.elementFromPoint(x,y)).cursor,{x,y});readings.push({peer,cursor:cursor==='not-allowed'?'NotAllowed':cursor==='default'?'Default':cursor});}return readings;}
const operations=[['initial',{}],['group-enabled',{group:false}],['peer-disabled',{peer:true}],['own-disabled',{own:true}],['group-disabled',{group:true}],['own-enabled',{own:false}],['override-inherit',{override:false}],['override-auto',{override:true}],['restored',{group:true,peer:false,own:false,override:true}]];
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark']){
  const page=await browser.newPage({viewport:{width:700,height:600}}),errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:4197/label-pointer.html?style=${style}&mode=${mode}`);await page.waitForFunction(()=>typeof window.updateLabelPointer==='function');const phases=[];
  for(const [op,patch] of operations){await page.evaluate(patch=>window.updateLabelPointer(patch),patch);await settle(page);for(const name of ['plain','override','peer','portal'])await click(page,name);phases.push({op,state:await read(page),cursors:await cursors(page)});}
  await click(page,'target');await page.keyboard.press('Tab');
  if(!await page.getByTestId('plain').evaluate(el=>el===document.activeElement))throw Error('pointer-events:none removed plain child from Tab traversal');
  await page.keyboard.press('Enter');await page.mouse.move(680,580);await settle(page);
  const frame=`artifacts/browser-label-pointer-${style}-${mode}-default.png`;await fs.mkdir(path.join(repo,'artifacts'),{recursive:true});await page.screenshot({path:path.join(repo,frame)});
  const swatches=await page.evaluate(()=>Object.fromEntries(['group-swatch','portal-swatch'].map(name=>{const box=document.querySelector(`[data-testid="${name}"]`).getBoundingClientRect();return [name,{x:box.x,y:box.y,width:box.width,height:box.height}];})));
  const keyboard={state:await read(page),frame,swatches,frameSha256:createHash('sha256').update(await fs.readFile(path.join(repo,frame))).digest('hex')};
  if(errors.length)throw Error(errors.join('; '));reports.push({style,mode,name:'default',phases,keyboard,stationary:await stationary(page)});await page.close();console.log(`${style}/${mode}: captured`);
 }
 const paths=[...Object.keys(previous.sources),'upstream/base/label.tsx','reference/label-pointer.html','reference/label-pointer.tsx','reference/capture-label-pointer.mjs'];
 const sources=Object.fromEntries(await Promise.all([...new Set(paths)].map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/label-pointer-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official Label pointer scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
