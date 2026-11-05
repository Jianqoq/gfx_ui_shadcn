// Pinned default HTML portals, native FieldSet ancestry and separate logical direction.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4201,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(r));});}
async function read(page){return page.evaluate(()=>{
 const controls=[...document.querySelectorAll('[data-control]')].map(node=>{
  node.focus();const focusable=document.activeElement===node;node.blur();
  return {name:node.dataset.testid,disabled:node.matches(':disabled'),ariaDisabled:node.getAttribute('aria-disabled')==='true',focusable};
 });
 const directions=Object.fromEntries([...document.querySelectorAll('[data-direction]')].map(n=>[n.dataset.direction,n.textContent]));
 const checkbox=document.querySelector('input[name="outside-checkbox"]');
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),controls,directions,checkboxInputDisabled:checkbox.matches(':disabled')};
});}
const operations=[['initial',{}],['host-enabled',{host:false}],['local-disabled',{local:true}],['own-disabled',{own:true}],
 ['host-disabled',{host:true}],['own-enabled',{own:false}],['direction-ltr',{direction:'ltr'}],['local-enabled',{local:false}],
 ['direction-rtl',{direction:'rtl'}],['restored',{host:true,local:false,own:false,direction:'rtl'}]];
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const name of ['dialog','popover','hover-card','tooltip']){
  const page=await browser.newPage({viewport:{width:700,height:820}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4201/portal-fieldset.html?style=${style}&mode=${mode}&case=${name}`);
  await page.waitForFunction(()=>typeof window.updatePortalFieldset==='function'&&document.querySelector('[data-testid="plain-button"]'));
  const phases=[];
  for(const [op,patch] of operations){await page.evaluate(p=>window.updatePortalFieldset(p),patch);await settle(page);phases.push({op,state:await read(page)});}
  const actions=[];
  for(const action of ['span','checkbox-pointer','checkbox-space','portal']){
   if(action==='checkbox-space')await page.keyboard.press('Space');
   else await page.locator(`[data-testid="${action==='span'?'outside-span':action==='portal'?'plain-button':'outside-checkbox'}"]`).click();
   await settle(page);actions.push({action,state:await read(page)});
   // read() probes focus independently; restore the keyboard action's intended root.
   if(action==='checkbox-pointer')await page.locator('[data-testid="outside-checkbox"]').focus();
  }
  if(errors.length)throw Error(`${style}/${mode}/${name}: ${errors.join('; ')}`);
  reports.push({style,mode,name,phases,actions});await page.close();console.log(`${style}/${mode}/${name}: captured`);
 }
 const paths=['button','input','checkbox','field','direction','dialog','popover','hover-card','tooltip'].map(n=>`upstream/base/${n}.tsx`);
 paths.push('reference/portal-fieldset.html','reference/portal-fieldset.tsx','reference/capture-portal-fieldset.mjs','reference/package-lock.json');
 const sources=Object.fromEntries(await Promise.all(paths.map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/portal-fieldset-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official portal scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} property states / ${reports.reduce((n,r)=>n+r.actions.length,0)} trusted actions`);
}finally{await browser?.close();await server.close();}
