// Independent pinned PreviewCard reference; no native expectations or geometry are synthesized.
import fs from 'node:fs/promises';import path from 'node:path';import assert from 'node:assert/strict';
import {createServer} from 'vite';import {chromium} from 'playwright-core';
const root=import.meta.dirname,out=path.join(root,'../artifacts'),server=await createServer({
  root,configFile:path.join(root,'vite.config.mjs'),configLoader:'native',
  cacheDir:path.join(out,'hover-cards-vite-cache'),optimizeDeps:{entries:['hover-cards.tsx']},
});let browser;
const settle=page=>page.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<3;i++){await Promise.all(document.getAnimations().filter(a=>a.effect?.getComputedTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{})));await new Promise(requestAnimationFrame);}});
const reading=page=>page.evaluate(()=>({focused:document.activeElement?.getAttribute('data-testid'),popup:[...document.querySelectorAll('[data-testid="content"]')].some(n=>!n.hasAttribute('data-closed')),counter:document.querySelector('[data-testid="action"]')?.textContent??null,...window.hoverCardState}));
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:960,height:720},deviceScaleFactor:1}),cases=[],errors=[];page.on('pageerror',e=>errors.push(e.message));await fs.mkdir(out,{recursive:true});
 for(const [style,mode,kind] of [['nova','light','default'],['nova','dark','default'],['vega','light','default'],['vega','dark','default'],['nova','light','controlled'],['nova','light','veto'],['nova','light','placeholder'],['nova','light','timed-close'],['nova','light','focus-switch']]) {
  await page.mouse.move(950,700);await page.goto(`http://127.0.0.1:4185/?scene=hover-cards&style=${style}&mode=${mode}&kind=${kind}${kind==='timed-close'?'&delay=0':''}`);await settle(page);const steps=[];const record=async action=>{await settle(page);steps.push({action,...await reading(page)});};
  await page.getByTestId('outside').focus();await record('initial');
  if(kind==='timed-close') {
   await page.mouse.move(150,96);await page.getByTestId('content').waitFor();await record('hover-open');
   await page.mouse.move(950,700);await page.waitForTimeout(100);await record('close-wait');await page.waitForTimeout(320);await record('close-done');cases.push({style,mode,kind,steps});continue;
  }
  if(kind==='focus-switch') {
   await page.getByTestId('trigger').focus();await page.waitForTimeout(100);await record('focus-wait');await page.waitForTimeout(550);await record('focus-open');
   await page.getByTestId('body').evaluate(n=>n.dataset.identity='retained');await page.getByTestId('second').focus();await record('focus-switch');assert.equal(await page.getByTestId('body').getAttribute('data-identity'),'retained');
   await page.getByTestId('outside').focus();await record('blur-trigger');cases.push({style,mode,kind,steps});continue;
  }
  await page.mouse.move(150,96);await page.waitForTimeout(100);
  assert.equal(await page.getByTestId('content').count(),0);await page.mouse.move(175,96);await page.waitForTimeout(230);assert.equal(await page.getByTestId('content').count(),0);await page.mouse.move(190,96);
  await page.waitForTimeout(350);await record('hover-open');
  if(kind==='placeholder') {
   await page.getByTestId('action').click();await record('action');await page.getByTestId('trigger').click();await record('reference-click');await page.getByTestId('outside').click();await record('outside');cases.push({style,mode,kind,steps});continue;
  }
  if(kind==='default') {
   const nodes=await page.evaluate(()=>[...document.querySelectorAll('[data-testid]')].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return{id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},role:n.getAttribute('role'),expanded:n.getAttribute('aria-expanded'),describedBy:n.getAttribute('aria-describedby'),duration:s.animationDuration};}));
   await page.screenshot({path:path.join(out,`browser-hover-cards-${style}-${mode}.png`)});
   const r=await page.getByTestId('content').boundingBox();await page.mouse.move(r.x+r.width/2,r.y+8);await page.waitForTimeout(80);await record('popup');
   await page.getByTestId('action').click();await record('action');
   await page.getByTestId('trigger').click();await record('reference-click');
   await page.mouse.move(750,536);await record('switch');
   await page.keyboard.press('Escape');await record('escape');
   await page.mouse.move(950,700);await page.waitForTimeout(380);await record('leave');
   await page.getByTestId('outside').focus();await record('focus-reset');
   await page.getByTestId('trigger').focus();await page.waitForTimeout(100);await record('focus-wait');await page.waitForTimeout(550);await record('focus-open');
   await page.getByTestId('action').focus();await record('focus-popup');await page.getByTestId('outside').focus();await record('blur');
   cases.push({style,mode,kind,nodes,steps});
  } else {
   if(kind==='controlled'){await page.getByTestId('control').click();await record('external-open');await page.getByTestId('outside').click();await record('outside');await page.keyboard.press('Escape');await record('escape');await page.getByTestId('control').click();await record('external-close');}
   else {await page.mouse.move(950,700);await page.waitForTimeout(380);await record('leave');await page.getByTestId('trigger').focus();await page.waitForTimeout(650);await record('focus-open');}
   cases.push({style,mode,kind,steps});
  }
 }
 assert.deepEqual(errors,[]);
 const output=process.argv[2]??path.join(root,'../tests/fixtures/hover-cards-browser.json');
 await fs.writeFile(output,JSON.stringify(cases,null,2)+'\n');
 console.log(`${cases.length} source HoverCard sequences, ${cases.reduce((n,c)=>n+c.steps.length,0)} readings`);
}finally{await browser?.close();await server.close();}
