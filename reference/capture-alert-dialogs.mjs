import assert from "node:assert/strict";import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,out=path.join(root,"../artifacts"),server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
const settle=page=>page.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<4;i++){await Promise.all(document.getAnimations().filter(a=>a.effect?.getComputedTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{})));await new Promise(r=>requestAnimationFrame(r));}});
async function metrics(page){return page.evaluate(()=>[...document.querySelectorAll('[data-testid]')].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return{id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},role:n.getAttribute("role"),ariaModal:n.getAttribute("aria-modal"),fontSize:s.fontSize,lineHeight:s.lineHeight,weight:s.fontWeight,display:s.display,columns:s.gridTemplateColumns,rows:s.gridTemplateRows,row:s.gridRow,column:s.gridColumn,gap:s.gap,padding:s.padding,margin:s.margin,textAlign:s.textAlign,alignItems:s.alignItems,justifyItems:s.justifyItems,animation:s.animationName,duration:s.animationDuration}}));}
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:960,height:720},deviceScaleFactor:1}),errors=[],scenes=[];page.on("pageerror",e=>errors.push(e.message));await fs.mkdir(out,{recursive:true});
 for(const style of ["nova","vega"])for(const mode of ["light","dark"])for(const size of ["default","sm"])for(const media of [false,true]) {
  await page.setViewportSize({width:960,height:720});await page.goto(`http://127.0.0.1:4185/?scene=alert-dialogs&style=${style}&mode=${mode}&size=${size}&media=${media?1:0}`);await settle(page);
  await page.getByTestId("trigger").click();await page.getByRole("alertdialog").waitFor();await settle(page);
  assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"cancel");assert.equal(await page.evaluate(()=>document.body.style.overflow),"hidden");
  const nodes=await metrics(page),prefix=`browser-alert-dialogs-${style}-${mode}-${size}-${media?"media":"plain"}`;
  assert.equal(nodes.find(n=>n.id==="content").duration,"0.1s");
  await page.mouse.move(950,700);await page.screenshot({path:path.join(out,prefix+".png"),animations:"disabled"});
  await page.mouse.click(10,700);assert.equal(await page.getByTestId("content").isVisible(),true);assert.equal((await page.evaluate(()=>window.alertState.events)).length,1);
  await page.getByTestId("action").click();assert.equal((await page.evaluate(()=>window.alertState)).actions,1);assert.equal(await page.getByTestId("content").isVisible(),true);
  await page.setViewportSize({width:480,height:720});await settle(page);const narrow=await metrics(page);
  await page.mouse.move(470,700);await page.screenshot({path:path.join(out,prefix+"-narrow.png"),animations:"disabled"});
  await page.keyboard.press("Escape");await page.getByTestId("content").waitFor({state:"hidden"});assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"trigger");
  await page.getByTestId("trigger").click();await settle(page);await page.getByTestId("cancel").click();await page.getByTestId("content").waitFor({state:"hidden"});
  const state=await page.evaluate(()=>window.alertState);assert.deepEqual(state.events.map(e=>e.reason),["trigger-press","escape-key","trigger-press","close-press"]);
  scenes.push({style,mode,size,media,nodes,narrow,state});
 }
 for(const kind of ["controlled","veto","false-policy"]) {
  await page.goto(`http://127.0.0.1:4185/?scene=alert-dialogs&kind=${kind}`);await settle(page);await page.getByTestId("trigger").click();await settle(page);
  if(kind==="controlled")assert.equal(await page.getByTestId("content").count(),0);
  else {await page.mouse.click(10,700);assert.equal(await page.getByTestId("content").isVisible(),true);await page.keyboard.press("Escape");await settle(page);assert.equal(await page.getByTestId("content").isVisible(),kind==="veto");}
  scenes.push({kind,state:await page.evaluate(()=>window.alertState)});
 }
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(out,"browser-alert-dialogs.json"),JSON.stringify(scenes,null,2)+"\n");console.log("Official Alert Dialog: 32 layout captures; forced modality/no-outside, first-tabbable focus, Action staying open, Escape/Cancel restoration and controlled/veto passed");
}finally{await browser?.close();await server.close();}
