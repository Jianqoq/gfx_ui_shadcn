import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname,server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});
let browser;
try{
 await server.listen();await fs.mkdir(path.join(root,"../artifacts"),{recursive:true});
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:760,height:580},deviceScaleFactor:1});
 const errors=[];page.on("pageerror",e=>errors.push(e.message));
 const cases=[];
 for(const style of ["nova","vega"])for(const mode of ["light","dark"])for(const axis of ["none","x","y","both"]){
  await page.goto("http://127.0.0.1:4185/tooltip-cursor.html?axis="+axis+"&style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  async function settle(){await page.evaluate(async()=>{const frame=()=>new Promise(requestAnimationFrame);await frame();await frame();await Promise.all(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{})));await frame();await frame();});}
  const states=[];
  async function capture(phase){
   await settle();
   const value=await page.evaluate(()=>{
    const box=n=>{const b=n.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
    const trigger=document.querySelector('[data-testid="trigger"]'),popup=document.querySelector('[data-testid="popup"]');
    return {trigger:box(trigger),popup:popup?box(popup):null,triggerTextAlign:getComputedStyle(trigger).textAlign,side:popup?.dataset.side,align:popup?.dataset.align,pointerBlocked:popup?getComputedStyle(popup.closest('[role="presentation"]')).pointerEvents==="none":false,focused:document.activeElement?.getAttribute("data-testid")};
   });
   states.push({phase,...value});
  }
  await page.mouse.move(180,205);await page.getByTestId("popup").waitFor();await capture("entered");
  assert.equal(states[0].pointerBlocked,axis==="both");
  assert.equal(states[0].triggerTextAlign,"center");
  const original=await page.getByTestId("popup").elementHandle();
  await page.mouse.move(290,220);await capture("moved");
  await page.evaluate(()=>window.trackingControls.setShift(true));await capture("layout-shift");
  await page.evaluate(()=>window.trackingControls.setAxis("none"));await capture("tracking-off");
  await page.evaluate(a=>window.trackingControls.setAxis(a),axis);await page.mouse.move(310,240);await capture("tracking-restored");
  assert(await original.evaluate(n=>n===document.querySelector('[data-testid="popup"]')));
  await page.keyboard.press("Escape");await settle();await page.mouse.move(740,560);await page.waitForTimeout(300);
  await page.getByTestId("trigger").focus();await page.getByTestId("popup").waitFor();await capture("keyboard");
  await page.mouse.move(220,230);await capture("keyboard-hover");
  const keyboard=states.at(-2),hover=states.at(-1);
  assert.deepEqual(hover.popup,keyboard.popup,"keyboard-opened tooltip must not switch to cursor positioning");
  await page.screenshot({path:path.join(root,"../artifacts","browser-tooltip-cursor-"+style+"-"+mode+"-"+axis+".png")});
  cases.push({style,mode,axis,states});
 }
 assert.deepEqual(errors,[]);
 await fs.writeFile(path.join(root,"../tests/fixtures/tooltip-cursor.json"),JSON.stringify(cases,null,2)+"\n");
 console.log(JSON.stringify(cases,null,2));
}finally{await browser?.close();await server.close();}
