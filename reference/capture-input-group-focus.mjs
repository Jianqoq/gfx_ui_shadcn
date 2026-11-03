// Observe source :focus-within behavior under a caller-authored combobox-content ancestor.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname, repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});
let browser;
const reports=[];
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const name of ['invalid','button-xs']) {
  const page=await browser.newPage({viewport:{width:760,height:540}});
  await page.goto(`http://127.0.0.1:4185/?scene=input-groups&style=${style}&mode=${mode}&case=${name}`,{waitUntil:'load'});
  await page.getByTestId('group').waitFor();await page.evaluate(()=>document.fonts.ready);
  // Only caller DOM attributes change; the installed official component source is untouched.
  await page.evaluate(()=>{
   const g=document.querySelector('[data-testid=group]');
   g.parentElement.dataset.slot='combobox-content';
  });
  const phases=[];
  const record=async op=>{
   await page.evaluate(async()=>{await Promise.all(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});
   phases.push({op,state:await page.evaluate(()=>{
    const g=document.querySelector('[data-testid=group]'),c=getComputedStyle(g);
    const rgba=color=>{const canvas=document.createElement('canvas');canvas.width=canvas.height=1;const ctx=canvas.getContext('2d');ctx.fillStyle=color;ctx.fillRect(0,0,1,1);return [...ctx.getImageData(0,0,1,1).data];};
    return {focusWithin:g.matches(':focus-within'),controlFocus:g.matches(':has([data-slot=input-group-control]:focus-visible)'),focused:document.activeElement?.getAttribute('data-testid')??null,border:c.borderTopColor,borderRgba:rgba(c.borderTopColor),hasRing:c.boxShadow.includes("0px 3px"),parentBorder:getComputedStyle(g.parentElement).borderTopColor,shadow:c.boxShadow};
   })});
  };
  await record('initial');await page.getByTestId('control').focus();await record('input');
  if(name==='button-xs'){await page.getByTestId('action').focus();await record('button');}
  await page.getByTestId('outside').focus();await record('outside');
  const nestedAddonOpacity=await page.evaluate(()=>{
   const g=document.querySelector('[data-testid=group]');
   const outer=document.createElement('div');outer.className='group/input-group';outer.dataset.disabled='true';
   g.before(outer);outer.append(g);g.dataset.disabled='false';
   return getComputedStyle(g.querySelector('[data-slot=input-group-addon]')).opacity;
  });
  reports.push({style,mode,name,phases,nestedAddonOpacity});await page.close();
 }
 const files=['upstream/base/input-group.tsx','upstream/base/input.tsx','upstream/base/button.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/input-groups.tsx','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts','reference/capture-input-group-focus.mjs'];
 const sources=Object.fromEntries(await Promise.all(files.map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/input-group-focus-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official combobox-ancestor scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally {await browser?.close();await server.close();}
