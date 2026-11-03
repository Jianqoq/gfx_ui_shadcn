// Timed pointer/focus behavior from the actual immutable Base Tooltip, independent of native code.
import fs from 'node:fs/promises';import path from 'node:path';import {createServer} from 'vite';import {chromium} from 'playwright-core';import assert from 'node:assert/strict';
const root=import.meta.dirname,server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});let browser;
const reading=page=>page.evaluate(()=>({focused:document.activeElement?.getAttribute('data-testid'),popups:[...document.querySelectorAll('[data-slot="tooltip-content"]')].filter(n=>!n.closest('[hidden]')&&!n.hasAttribute('data-closed')).map(n=>n.dataset.testid),events:[...window.tooltipState.events]}));
const frames=page=>page.evaluate(async()=>{for(let i=0;i<2;i++)await new Promise(requestAnimationFrame);});
const settled=page=>page.evaluate(async()=>{await document.fonts.ready;await Promise.all(document.getAnimations().filter(a=>a.effect?.getComputedTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{})));});
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const page=await browser.newPage({viewport:{width:640,height:840},deviceScaleFactor:1});const cases=[],errors=[];page.on('pageerror',e=>errors.push(e.message));
 for(const name of ['focus-hover','no-hover-popup','controlled-open']) {
  await page.goto(`http://127.0.0.1:4185/?scene=tooltips&interactive=1${name==='no-hover-popup'?'&noHover=1&closeDelay=200':name==='controlled-open'?'&controlled=1':''}`);await settled(page);
  const steps=[];const record=async action=>{await frames(page);steps.push({action,...await reading(page)});};
  await record('initial');
  if(name==='controlled-open') {
   await page.getByTestId('control').click();await record('control-open');await page.getByTestId('a-popup').waitFor();await settled(page);await record('wait-open-a');
   await page.getByTestId('control').click();await record('control-close');await settled(page);await record('wait-closed-a');
   cases.push({name,steps});continue;
  }
  if(name==='focus-hover'){await page.getByTestId('a-trigger').focus();await record('focus-a');}
  await page.mouse.move(190,160);await record('hover-a');await page.getByTestId('a-popup').waitFor();await settled(page);await record('wait-open-a');
  if(name==='focus-hover'){await page.mouse.move(630,830);await record('leave');}
  else {
   const r=await page.getByTestId('a-popup').boundingBox();await page.mouse.move(r.x+r.width/2,r.y+r.height/2);await record('popup');
   await page.waitForTimeout(40);await record('wait-40');await page.waitForTimeout(260);await record('wait-260');
  }
  cases.push({name,steps});
 }
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(root,'../tests/fixtures/tooltip-input-edges.json'),JSON.stringify(cases,null,2)+'\n');console.log(JSON.stringify(cases,null,2));
}finally{await browser?.close();await server.close();}
