import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..'),server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});let browser;
async function settle(page){await page.evaluate(async()=>{await Promise.all(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});}
async function state(page){return page.evaluate(()=>{const b=e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height}};return {focused:document.activeElement?.getAttribute('data-testid')??null,count:Number(document.querySelector('[data-testid=count]').textContent),parts:Object.fromEntries(['action','note','icon','copy'].map(id=>{const e=document.querySelector(`[data-testid=${id}]`),s=getComputedStyle(e);return [id,{box:b(e),css:{opacity:s.opacity,color:s.color,background:s.backgroundColor,border:s.borderColor,shadow:s.boxShadow,radius:s.borderRadius,font:s.fontSize,weight:s.fontWeight}}]}))}});}
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const size of ['xs','sm','icon-xs','icon-sm'])for(const variant of ['ghost','default','outline']){
  const page=await browser.newPage({viewport:{width:400,height:180}});
  await page.goto(`http://127.0.0.1:4185/?scene=input-group-parts&style=${style}&mode=${mode}&size=${size}&variant=${variant}`,{waitUntil:'load'});await page.getByTestId('action').waitFor();await page.evaluate(()=>document.fonts.ready);
  const phases=[],record=async op=>{await settle(page);const frame=`artifacts/browser-input-group-parts-${style}-${mode}-${size}-${variant}-${op}.png`;await page.screenshot({path:path.join(repo,frame)});phases.push({op,frame,state:await state(page)});};
  await page.mouse.move(380,160);await record('initial');
  await page.getByTestId('action').hover();await record('hover');
  await page.mouse.move(380,160);await page.keyboard.press('Tab');await record('focus');
  await page.keyboard.down('Space');await record('space-down');
  await page.keyboard.up('Space');await record('space-up');
  reports.push({style,mode,size,variant,phases});await page.close();if(reports.length%12===0)console.log(`${reports.length} official input group part scenes`);
 }
 const paths=['upstream/base/input-group.tsx','upstream/base/button.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/input-group-parts.tsx','reference/capture-input-group-parts.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/input-group-parts-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official part scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
