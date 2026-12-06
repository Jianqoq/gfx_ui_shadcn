import { assertTrigger } from "./popup-trigger.mjs";
import assert from "node:assert/strict";import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,out=path.join(root,"../artifacts"),server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
const settle=page=>page.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<4;i++){await Promise.all(document.getAnimations().filter(a=>a.effect?.getComputedTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{})));await new Promise(r=>requestAnimationFrame(r));}});
const metrics=page=>page.evaluate(()=>[...document.querySelectorAll('[data-testid]')].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return{id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},fontSize:s.fontSize,lineHeight:s.lineHeight,weight:s.fontWeight,side:n.dataset.side,align:n.dataset.align,role:n.getAttribute("role"),label:n.getAttribute("aria-labelledby"),description:n.getAttribute("aria-describedby")};}));
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:960,height:720},deviceScaleFactor:1}),errors=[],scenes=[];page.on("pageerror",e=>errors.push(e.message));await fs.mkdir(out,{recursive:true});
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  await page.setViewportSize({width:960,height:720});await page.goto(`http://127.0.0.1:4185/?scene=popovers&style=${style}&mode=${mode}`);await settle(page);
  await assertTrigger(page, "trigger");
  await assertTrigger(page, "second");
  await page.getByTestId("trigger").click();await page.getByRole("dialog").waitFor();await settle(page);
  await assertTrigger(page, "trigger", "content");
  await assertTrigger(page, "second");
  assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"action");
  const nodes=await metrics(page),prefix=`browser-popovers-${style}-${mode}`;
  await page.mouse.move(950,700);await page.screenshot({path:path.join(out,prefix+".png"),animations:"disabled"});
  await page.getByTestId("outside").click();await settle(page);assert.equal(await page.getByTestId("content").count(),0);assert.equal((await page.evaluate(()=>window.popoverState)).actions,1);
  await page.getByTestId("trigger").click();await settle(page);const marker=await page.getByTestId("content").evaluate(n=>{n.dataset.identity="retained";return n.dataset.identity});
  await page.getByTestId("second").click();await settle(page);assert.equal(await page.getByTestId("content").getAttribute("data-identity"),marker);
  await assertTrigger(page, "trigger");
  await assertTrigger(page, "second", "content");
  const switched=await metrics(page);await page.keyboard.press("Escape");await settle(page);assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"second");
  await assertTrigger(page, "trigger");
  await assertTrigger(page, "second");
  scenes.push({style,mode,nodes,switched,state:await page.evaluate(()=>window.popoverState)});
 }
 for(const kind of ["controlled","veto","modal"]) {
  await page.goto(`http://127.0.0.1:4185/?scene=popovers&kind=${kind}`);await settle(page);await page.getByTestId("trigger").click();await settle(page);
  if(kind==="controlled") {
   assert.equal(await page.getByTestId("content").count(),0);
   await assertTrigger(page, "trigger");
  } else {
   await assertTrigger(page, "trigger", "content");
   await assertTrigger(page, "second");
   await page.mouse.click(550,96);await settle(page);assert.equal((await page.evaluate(()=>window.popoverState)).actions,kind==="veto"?1:0);
   if(kind==="modal") {await page.getByTestId("trigger").click();await settle(page);await page.getByTestId("trigger").click();await settle(page);assert.equal(await page.getByTestId("content").count(),0);}
  }
  scenes.push({kind,state:await page.evaluate(()=>window.popoverState),nodes:await metrics(page)});
 }
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(out,"browser-popovers.json"),JSON.stringify(scenes,null,2)+"\n");console.log("Official Popover: four visual scenes, focus, non-consuming outside click, retained multi-trigger switching, Escape, controlled/veto/modal passed");
}finally{await browser?.close();await server.close();}
