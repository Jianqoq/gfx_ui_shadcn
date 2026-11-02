import assert from "node:assert/strict";import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,out=path.join(root,"../artifacts"),server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
const settle=page=>page.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<3;i++){await Promise.all(document.getAnimations().filter(a=>a.effect?.getComputedTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{})));await new Promise(r=>requestAnimationFrame(r));}});
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:960,height:720},deviceScaleFactor:1}),errors=[],scenes=[];page.on("pageerror",e=>errors.push(e.message));await fs.mkdir(out,{recursive:true});
 const reset=async(kind="hover",extra="")=>{await page.mouse.move(950,700);await page.goto(`http://127.0.0.1:4185/?scene=popovers&kind=${kind}${extra}`);await settle(page);await page.getByTestId("outside").focus();};
 const waitOpen=async()=>{await page.getByTestId("content").waitFor();await settle(page);};
 const record=async(name)=>scenes.push({name,state:await page.evaluate(()=>window.popoverState),focused:await page.evaluate(()=>document.activeElement?.dataset.testid??null)});
 await reset();await page.getByTestId("trigger").hover();await page.waitForTimeout(100);assert.equal(await page.getByTestId("content").count(),0);
 await page.mouse.move(178,96);await page.waitForTimeout(210);assert.equal(await page.getByTestId("content").count(),0,"rest delay must restart after real motion");await waitOpen();assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"outside");
 await page.mouse.move(178,150);await page.waitForTimeout(100);assert.equal(await page.getByTestId("content").isVisible(),true,"pointer must cross the gap into Popup");await page.mouse.move(950,700);await page.getByTestId("content").waitFor({state:"hidden"});await record("rest-and-corridor");
 await reset("hover","&delay=0&closeDelay=150");await page.getByTestId("trigger").hover();await waitOpen();await page.mouse.move(950,700);await page.waitForTimeout(45);assert.equal(await page.getByTestId("content").isVisible(),true);await page.getByTestId("content").waitFor({state:"hidden"});await record("close-delay");
 await reset("hover","&delay=0");await page.getByTestId("trigger").hover();await waitOpen();await page.getByTestId("trigger").click();await settle(page);assert.equal(await page.getByTestId("content").isVisible(),true);assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"action");await page.mouse.move(950,700);await page.waitForTimeout(80);assert.equal(await page.getByTestId("content").isVisible(),true);await page.getByTestId("trigger").click();await page.getByTestId("content").waitFor({state:"hidden"});await record("fast-click-sticks");
 await reset("hover","&delay=0");await page.getByTestId("trigger").hover();await waitOpen();await page.waitForTimeout(550);await page.getByTestId("trigger").click();await page.getByTestId("content").waitFor({state:"hidden"});await record("patient-click-closes");
 await reset("hover","&delay=0");await page.getByTestId("trigger").hover();await waitOpen();await page.getByTestId("content").evaluate(n=>n.dataset.identity="retained");await page.getByTestId("second").hover();await settle(page);assert.equal(await page.getByTestId("content").getAttribute("data-identity"),"retained");await page.keyboard.press("Escape");await page.getByTestId("content").waitFor({state:"hidden"});assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"outside");await record("hover-switch-and-escape");
 for(const kind of ["hover-controlled","hover-veto","hover-disabled","hover-modal"]) {
  await reset(kind,"&delay=0");await page.mouse.move(158,96);await page.waitForTimeout(160);
  if(kind==="hover-disabled"||kind==="hover-controlled") assert.equal(await page.getByTestId("content").count(),0);
  else {await waitOpen();assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"outside");await page.mouse.move(950,700);await page.waitForTimeout(160);assert.equal(await page.getByTestId("content").count()>0,kind==="hover-veto");}
  await record(kind);
 }
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(out,"browser-popover-hover.json"),JSON.stringify(scenes,null,2)+"\n");console.log(`Pinned Base hover: ${scenes.length} native-comparable event, completion, focus and activation sequences passed`);
}finally{await browser?.close();await server.close();}
