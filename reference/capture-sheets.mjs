import {checkSheetReversal, checkSheetSideChanges} from "./check-sheet-reversal.mjs";
import { assertTrigger } from "./popup-trigger.mjs";
import assert from "node:assert/strict";
import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,out=path.join(root,"../artifacts"),server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
const settle=page=>page.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<4;i++){await Promise.all(document.getAnimations().filter(a=>a.effect?.getComputedTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{})));await new Promise(r=>requestAnimationFrame(r));}});
async function read(page){return page.evaluate(()=>{const canvas=document.createElement("canvas"),ctx=canvas.getContext("2d");const rgb=color=>{ctx.clearRect(0,0,1,1);ctx.fillStyle=color;ctx.fillRect(0,0,1,1);return [...ctx.getImageData(0,0,1,1).data].slice(0,3).join(",")};return [...document.querySelectorAll('[data-testid], [data-slot="sheet-overlay"], [data-slot="sheet-close"]')].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return{id:n.dataset.testid||n.dataset.slot,box:{x:b.x,y:b.y,width:b.width,height:b.height},background:rgb(s.backgroundColor),foreground:rgb(s.color),fontSize:s.fontSize,lineHeight:s.lineHeight,gap:s.gap,padding:s.padding,shadow:s.boxShadow,border:[s.borderTopWidth,s.borderRightWidth,s.borderBottomWidth,s.borderLeftWidth],duration:s.transitionDuration,easing:s.transitionTimingFunction,heading:n.tagName,modal:n.getAttribute("aria-modal"),labelledby:n.getAttribute("aria-labelledby"),describedby:n.getAttribute("aria-describedby")}});});}
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:960,height:720},deviceScaleFactor:1}),errors=[],scenes=[];page.on("pageerror",e=>errors.push(e.message));
 await fs.mkdir(out,{recursive:true});
 for(const style of ["nova","vega"])for(const mode of ["light","dark"])for(const side of ["top","right","bottom","left"]) {
  await page.setViewportSize({width:960,height:720});await page.goto(`http://127.0.0.1:4185/?scene=sheets&style=${style}&mode=${mode}&side=${side}`);await settle(page);
  await assertTrigger(page, "trigger");
  await page.getByTestId("trigger").click();await page.getByTestId("content").waitFor({state:"visible"});await settle(page);
  await assertTrigger(page, "trigger", "content");
  assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"name");
  const nodes=await read(page);const popup=nodes.find(n=>n.id==="content");assert.equal(popup.background,mode==="light"?"255,255,255":"23,23,23");assert.equal(popup.duration,"0.2s");assert.equal(popup.easing,"cubic-bezier(0.4, 0, 0.2, 1)");
  assert.equal(popup.box.width,side==="left"||side==="right"?384:960);
  await page.mouse.move(950,710);await page.screenshot({path:path.join(out,`browser-sheets-${style}-${mode}-${side}.png`),animations:"disabled"});
  await page.setViewportSize({width:480,height:720});await settle(page);const narrow=await read(page);await page.screenshot({path:path.join(out,`browser-sheets-${style}-${mode}-${side}-narrow.png`),animations:"disabled"});
  assert.equal(narrow.find(n=>n.id==="content").box.width,side==="left"||side==="right"?360:480);
  const tabs=[];for(let i=0;i<4;i++){await page.keyboard.press("Tab");await page.evaluate(()=>new Promise(r=>requestAnimationFrame(r)));tabs.push(await page.evaluate(()=>document.activeElement.dataset.testid||document.activeElement.getAttribute("data-slot")));}
  assert.equal(tabs.at(-1),"name");
  await page.keyboard.press("Escape");await page.getByTestId("content").waitFor({state:"hidden"});assert.equal(await page.evaluate(()=>document.activeElement.dataset.testid),"trigger");
  await page.getByTestId("trigger").click();await settle(page);assert.equal(await page.getByTestId("name").inputValue(),"Ada Lovelace");await page.getByTestId("cancel").click();await page.getByTestId("content").waitFor({state:"hidden"});
  await assertTrigger(page, "trigger");
  const events=await page.evaluate(()=>window.sheetEvents);assert.deepEqual(events.map(e=>e.reason),["trigger-press","escape-key","trigger-press","close-press"]);
  scenes.push({style,mode,side,nodes,narrow,tabs,events});
 }
 await checkSheetReversal(page, "http://127.0.0.1:4185");
 await checkSheetSideChanges(page, "http://127.0.0.1:4185");
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(out,"browser-sheets.json"),JSON.stringify(scenes,null,2)+"\n");console.log(`Official Sheet: ${scenes.length} edge/style/mode scenes, responsive widths, initial focus, Tab cycle, Escape/close restoration and events passed`);
}finally{await browser?.close();await server.close();}
