import assert from "node:assert/strict";import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,out=path.join(root,"../artifacts"),server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
const settle=p=>p.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<3;i++){await Promise.all(document.getAnimations().map(a=>a.finished.catch(()=>{})));await new Promise(r=>requestAnimationFrame(r));}});
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:640,height:360},deviceScaleFactor:1}),scenes=[],errors=[];page.on("pageerror",e=>errors.push(e.message));await fs.mkdir(out,{recursive:true});
 for(const style of ["nova","vega"])for(const mode of ["light","dark"])for(const width of [640,320])for(const custom of [false,true]) {
  await page.setViewportSize({width,height:360});await page.goto(`http://127.0.0.1:4185/?scene=breadcrumbs&style=${style}&mode=${mode}&customColor=${custom?1:0}`);await settle(page);await page.mouse.move(width-5,355);
  const nodes=await page.evaluate(()=>[...document.querySelectorAll('[data-testid]')].map(n=>{const r=n.getBoundingClientRect(),s=getComputedStyle(n);return{id:n.dataset.testid,box:{x:r.x,y:r.y,width:r.width,height:r.height},role:n.getAttribute('role'),label:n.getAttribute('aria-label'),current:n.getAttribute('aria-current'),disabled:n.getAttribute('aria-disabled'),hidden:n.getAttribute('aria-hidden'),fontSize:s.fontSize,lineHeight:s.lineHeight,weight:s.fontWeight,color:s.color,gap:s.gap};}));
  assert.equal(nodes.find(n=>n.id==='page').current,'page');assert.equal(nodes.find(n=>n.id==='page').disabled,'true');for(const id of ['sep1','sep2','sep3','more'])assert.equal(nodes.find(n=>n.id===id).hidden,'true');
  const prefix=`browser-breadcrumbs-${style}-${mode}-${width}${custom?"-custom":""}`;await page.screenshot({path:path.join(out,prefix+'.png')});
  await page.getByTestId('home').hover();await settle(page);await page.screenshot({path:path.join(out,prefix+'-hover.png')});
  await page.getByTestId('home').focus();await page.keyboard.press('Enter');assert.equal((await page.evaluate(()=>window.breadcrumbState)).events,'#home;');
  await page.keyboard.press('Space');assert.equal((await page.evaluate(()=>window.breadcrumbState)).events,'#home;');
  await page.keyboard.press('Tab');assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),'docs');
  await page.getByTestId('docs').click();await page.waitForFunction(()=>window.breadcrumbState.events==='#home;#components;');assert.equal((await page.evaluate(()=>window.breadcrumbState)).events,'#home;#components;');
  scenes.push({style,mode,width,custom,nodes,events:(await page.evaluate(()=>window.breadcrumbState)).events});
 }
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(out,'browser-breadcrumbs.json'),JSON.stringify(scenes,null,2)+'\n');console.log(`Official Breadcrumb: ${scenes.length} native-comparable scenes, current-page/hidden semantics and Enter/Space/Tab navigation passed`);
}finally{await browser?.close();await server.close();}
