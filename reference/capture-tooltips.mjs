// Actual immutable Base tooltip behavior, not native policy assumptions.
import fs from 'node:fs/promises';import path from 'node:path';import assert from 'node:assert/strict';import {createServer} from 'vite';import {chromium} from 'playwright-core';
const root=import.meta.dirname,out=path.join(root,'../artifacts'),server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});let browser;
const settle=page=>page.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<3;i++){await Promise.all(document.getAnimations().filter(a=>a.effect?.getComputedTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{})));await new Promise(r=>requestAnimationFrame(r));}});
const reading=page=>page.evaluate(()=>({focused:document.activeElement?.getAttribute('data-testid'),popups:[...document.querySelectorAll('[data-slot="tooltip-content"]')].filter(n=>!n.closest('[hidden]')&&!n.hasAttribute('data-closed')).map(n=>n.dataset.testid),events:[...window.tooltipState.events]}));
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const page=await browser.newPage({viewport:{width:640,height:840},deviceScaleFactor:1});const scenes=[],cases=[],errors=[];page.on('pageerror',e=>errors.push(e.message));
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const rtl of [false,true])for(const flow of ['ltr','rtl']) {
  await page.goto(`http://127.0.0.1:4185/?scene=tooltips&style=${style}&mode=${mode}&rtl=${rtl?1:0}&flow=${flow}`);await settle(page);
  const nodes=await page.evaluate(()=>[...document.querySelectorAll('[data-testid], [data-slot="tooltip-content"]>div')].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return{id:n.dataset.testid??n.parentElement.dataset.testid+'-arrow',tag:n.tagName,role:n.getAttribute('role'),describedBy:n.getAttribute('aria-describedby'),expanded:n.getAttribute('aria-expanded'),hasPopup:n.getAttribute('aria-haspopup'),tabIndex:n.tabIndex,box:{x:b.x,y:b.y,width:b.width,height:b.height},fontSize:s.fontSize,lineHeight:s.lineHeight,color:s.color,background:s.backgroundColor,padding:s.padding,radius:s.borderTopLeftRadius,side:n.getAttribute('data-side'),transform:s.transform,translate:s.translate,rotate:s.rotate,css:{left:s.left,top:s.top,right:s.right,bottom:s.bottom}};}));
  await page.mouse.move(630,830);await page.screenshot({path:path.join(out,`browser-tooltips-${style}-${mode}-${rtl?'rtl':'ltr'}-${flow}.png`)});scenes.push({style,mode,rtl,flow,nodes});
 }
 for(const [style,mode,kind] of [['nova','light','default'],['nova','dark','default'],['vega','light','default'],['vega','dark','default'],['nova','light','veto'],['nova','light','controlled'],['nova','light','keepOnClick']]) {
  await page.goto(`http://127.0.0.1:4185/?scene=tooltips&interactive=1&style=${style}&mode=${mode}&${kind==='default'?'':kind+'=1'}`);await settle(page);const steps=[];const record=async action=>{await settle(page);steps.push({action,...await reading(page)});};
  await record('initial');await page.mouse.move(190,160);await record('hover-a');
  let layout;
  if(kind==='default') {
   await page.screenshot({path:path.join(out,`browser-tooltip-input-${style}-${mode}.png`)});
   layout=await page.evaluate(()=>[...document.querySelectorAll('[data-testid]')].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return{id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},duration:s.animationDuration,timing:s.animationTimingFunction};}));
  }
  if(kind==='keepOnClick'){await page.getByTestId('a-trigger').click();await record('click-a');}
  await page.keyboard.press('Escape');await record('escape');await page.mouse.move(630,830);await record('leave');await page.keyboard.press('Tab');await record('tab-a');await page.keyboard.press('Tab');await record('tab-b');await page.getByTestId('b-trigger').click();await record('click-b');await page.getByTestId('outside').click();await record('outside');await page.getByTestId('disable').click();await record('disable-a');await page.getByTestId('a-trigger').focus();await record('focus-disabled-a');cases.push({style,mode,kind,layout,steps});
 }
 const clients=[];
 for(const border of [0,2]) {
  await page.goto(`http://127.0.0.1:4185/?scene=tooltips&style=nova&mode=light&border=${border}`);await settle(page);
  for(const align of ['start','center','end']) {
   const entry=await page.getByTestId('top-'+align+'-popup').evaluate(n=>{const p=getComputedStyle(n),a=document.querySelector('[data-testid="'+n.dataset.testid.replace('-popup','-trigger')+'"]').getBoundingClientRect();const r=n.querySelector('[aria-hidden]').getBoundingClientRect();return {arrowBounds:{x:r.x,y:r.y,width:r.width,height:r.height},anchor:{x:a.x,y:a.y,width:a.width,height:a.height},origin:p.transformOrigin.split(' ').slice(0,2).map(parseFloat),arrowOffset:parseFloat(getComputedStyle(n.querySelector('[aria-hidden]')).left),client:[n.clientWidth,n.clientHeight]};});
   clients.push({border,align,...entry});
  }
 }
 await fs.writeFile(path.join(root,'../tests/fixtures/tooltip-client-boxes.json'),JSON.stringify(clients,null,2)+'\n');
 await page.goto('http://127.0.0.1:4185/?scene=tooltips&style=nova&mode=light&multi=1');await settle(page);
 const composition=await page.evaluate(()=>{const box=n=>{const r=n.getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height};};return {anchor:box(document.querySelector('[data-testid="top-start-trigger"]')),popup:box(document.querySelector('[data-testid="top-start-popup"]')),children:[0,1].map(i=>box(document.querySelector('[data-testid="top-start-text-'+i+'"]')))};});
 await fs.writeFile(path.join(root,'../tests/fixtures/tooltip-composition.json'),JSON.stringify(composition,null,2)+'\n');
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(root,'../tests/fixtures/tooltips-browser-layout.json'),JSON.stringify(scenes,null,2)+'\n');await fs.writeFile(path.join(root,'../tests/fixtures/tooltips-browser-transactions.json'),JSON.stringify(cases,null,2)+'\n');console.log(`${scenes.length} actual Tooltip scenes; ${cases.length} transaction sequences`);console.log(JSON.stringify(scenes[0].nodes.slice(0,4),null,2));console.log(JSON.stringify(cases[0],null,2));
}finally{await browser?.close();await server.close();}
