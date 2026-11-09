import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname,server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});
let browser;
try{
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:760,height:580},deviceScaleFactor:1});
 const cases=[],errors=[];page.on("pageerror",e=>errors.push(e.message));
 async function settle(){await page.evaluate(async()=>{await new Promise(requestAnimationFrame);await new Promise(requestAnimationFrame);await Promise.all(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{})));await new Promise(requestAnimationFrame);});}
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]){
  await page.goto("http://127.0.0.1:4185/tooltip-cursor.html?axis=none&style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  await page.mouse.move(740,560);
  const states=[];
  async function record(phase){
   await settle();
   const data=await page.getByTestId("trigger").evaluate(n=>{
    const s=getComputedStyle(n),b=n.getBoundingClientRect();
    return {box:{x:b.x,y:b.y,width:b.width,height:b.height},focused:n===document.activeElement,focusVisible:n.matches(":focus-visible"),outlineColor:s.outlineColor,outlineWidth:s.outlineWidth,outlineStyle:s.outlineStyle,outlineOffset:s.outlineOffset,borderRadius:s.borderRadius,boxShadow:s.boxShadow,colorScheme:s.colorScheme,foreground:s.color};
   });
   states.push({phase,...data});
   await page.screenshot({path:path.join(root,"../artifacts","browser-action-focus-"+style+"-"+mode+"-"+phase+".png")});
  }
  await record("idle");
  await page.keyboard.press("Tab");await record("keyboard");
  assert.equal(states.at(-1).focusVisible,true);
  for(const radius of [0,3,20]){
   await page.getByTestId("trigger").evaluate((n,r)=>n.style.borderRadius=r+"px",radius);
   await record("radius-"+radius);
  }
  await page.getByTestId("trigger").evaluate(n=>n.style.borderRadius="8px");
  await page.getByTestId("trigger").click();await page.mouse.move(740,560);await record("same-owner-pointer");
  assert.equal(states.at(-1).focusVisible,true);
  await page.getByTestId("outside").click();
  await page.getByTestId("trigger").click();await page.mouse.move(740,560);await record("pointer");
  assert.equal(states.at(-1).focusVisible,false);
  await page.keyboard.press("ArrowRight");await record("keyboard-again");
  assert.equal(states.at(-1).focusVisible,true);
  await page.getByTestId("outside").focus();await record("blurred");
  assert.equal(states.at(-1).focusVisible,false);
  cases.push({style,mode,states});
 }
 assert.deepEqual(errors,[]);
 await fs.writeFile(path.join(root,"../tests/fixtures/native-action-focus.json"),JSON.stringify(cases,null,2)+"\n");
 console.log(JSON.stringify(cases,null,2));
}finally{await browser?.close();await server.close();}
