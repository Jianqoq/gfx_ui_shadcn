import {readPortalTheme} from './portal-theme.mjs';
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4207,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));});}
async function read(page){const portalTheme=await readPortalTheme(page);const value=await page.evaluate(()=>{
 const box=e=>{const r=e.getBoundingClientRect();return{x:r.x,y:r.y,width:r.width,height:r.height};};
 const input=document.querySelector('[data-testid=input]'),popup=document.querySelector('[data-testid=content]');
 return {anchor:box(document.querySelector('[data-testid=anchor]')),input:box(input),popup:popup?box(popup):null,expanded:input.getAttribute('aria-expanded'),opacity:popup?getComputedStyle(popup.parentElement).opacity:null,
 options:[...document.querySelectorAll('[role=option]')].map(e=>({name:e.getAttribute('data-testid'),box:box(e)}))};
 });return {...value,portalTheme};}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const kind of ['input','bare']){
  const suffix=kind==='bare'?'-bare':'';
  const page=await browser.newPage({viewport:{width:900,height:650}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4207/combobox-anchor.html?style=${style}&mode=${mode}&kind=${kind}`);await page.getByTestId('input').waitFor();await settle(page);await page.getByTestId('input').click();await settle(page);
  const phases=[{op:'open',state:await read(page)}];
  for(const op of ['resize','move','reset']){await page.evaluate(op=>window.anchorCommand(op),op);await settle(page);phases.push({op,state:await read(page)});}
  if(errors.length)throw Error(errors.join('; '));
  const frame=`artifacts/browser-combobox-anchor-${style}-${mode}${suffix}.png`;await page.screenshot({path:path.join(repo,frame)});
  reports.push({style,mode,kind,phases,frame,frameSha256:createHash('sha256').update(await fs.readFile(path.join(repo,frame))).digest('hex')});await page.close();console.log(`${style}/${mode}/${kind}: ${phases.length} anchor states`);
 }
 const names=['reference/document-theme.ts','reference/portal-theme.mjs','upstream/base/combobox.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/combobox-anchor.html','reference/combobox-anchor.tsx','reference/capture-combobox-anchor.mjs','reference/generate.mjs','reference/generated/reference.css','reference/package-lock.json','reference/vite.config.mjs','assets/Inter.ttf',
 ...['combobox/positioner/ComboboxPositioner.mjs','combobox/input/ComboboxInput.mjs','combobox/root/ComboboxRoot.mjs','utils/useAnchorPositioning.mjs'].map(p=>'reference/node_modules/@base-ui/react/'+p)];
 const sources=Object.fromEntries(await Promise.all(names.map(async name=>[name,createHash('sha256').update(await fs.readFile(path.join(repo,name))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/combobox-anchor-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
}finally{await browser?.close();await server.close();}
