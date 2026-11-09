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
 const page=await browser.newPage({viewport:{width:760,height:650},deviceScaleFactor:1});
 const errors=[];page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]){
  await page.goto("http://127.0.0.1:4185/accordion-rich.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  const evidence=[];
  async function settle(){await page.evaluate(async()=>{const frame=()=>new Promise(requestAnimationFrame);await frame();await frame();const animations=[...document.querySelectorAll("*")].flatMap(n=>n.getAnimations()).filter(a=>a.effect?.getTiming().iterations!==Infinity);await Promise.all(animations.map(a=>a.finished.catch(()=>{})));await frame();await frame();});}
  async function capture(phase){
   await settle();
   const boxes=await page.evaluate(()=>[...document.querySelectorAll("[data-testid]")].filter(n=>{const b=n.getBoundingClientRect();return b.width>0&&b.height>0;}).map(n=>{
    const b=n.getBoundingClientRect(),s=getComputedStyle(n);
    return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},marginBottom:s.marginBottom,fontSize:s.fontSize,lineHeight:s.lineHeight,
     underline:s.textDecorationLine,underlineOffset:s.textUnderlineOffset,color:s.color,fragments:[...n.getClientRects()].map(b=>({x:b.x,y:b.y,width:b.width,height:b.height}))};
   }));
   evidence.push({phase,boxes});
   await page.screenshot({path:path.join(root,"../artifacts","browser-accordion-rich-"+style+"-"+mode+"-"+phase+".png")});
  }
  await page.mouse.move(750,640);await capture("initial");
  for(const id of ["paragraph-first","paragraph-second"])assert.equal(await page.getByTestId(id).evaluate(n=>getComputedStyle(n).marginBottom),"16px");
  assert.equal(await page.getByTestId("guide").evaluate(n=>getComputedStyle(n).textUnderlineOffset),"3px");
  assert.equal(await page.getByTestId("guide").evaluate(n=>getComputedStyle(n).textDecorationLine),"underline");
  const originalGuide=await page.getByTestId("guide").elementHandle();
  const fragments=await page.getByTestId("guide").evaluate(n=>[...n.getClientRects()].map(b=>({x:b.x,y:b.y,width:b.width,height:b.height})));
  assert(fragments.length>1,"fixture must exercise a wrapped anchor");
  const last=fragments.at(-1);await page.mouse.move(last.x+8,last.y+last.height/2);await capture("hover");
  await page.getByTestId("guide").focus();await page.mouse.move(750,640);
  await page.keyboard.press("Space");assert.equal(await page.getByTestId("status").textContent(),"Retention off · 0 navigations");
  await page.keyboard.press("Enter");assert.equal(await page.getByTestId("status").textContent(),"Retention off · 1 navigations");
  await capture("focus");
  assert(await originalGuide.evaluate(n=>n===document.querySelector('[data-testid="guide"]')),"paint states recreated the source anchor");
  await page.getByTestId("editor").fill("Changed value");
  const trigger=page.getByTestId("trigger"),b=await trigger.boundingBox();
  await page.mouse.click(b.x+32,b.y+b.height/2);
  assert(await trigger.evaluate(n=>n===document.activeElement),"clicking custom caption must focus its button");
  await settle();assert.equal(await page.getByTestId("editor").count(),0);await capture("closed");
  await page.keyboard.press("Space");await page.getByTestId("editor").waitFor();await settle();
  assert.equal(await page.getByTestId("editor").inputValue(),"Fresh value");
  await page.mouse.move(750,640);await capture("reopened");
  await page.getByTestId("keep").click();await page.getByTestId("editor").fill("Retained value");
  await trigger.click();await settle();assert.equal(await page.getByTestId("editor").isVisible(),false);
  await trigger.click();await settle();assert.equal(await page.getByTestId("editor").inputValue(),"Retained value");
  await page.mouse.move(750,640);await capture("retained");
  await fs.writeFile(path.join(root,"../artifacts","browser-accordion-rich-"+style+"-"+mode+".json"),JSON.stringify({states:evidence,steps:["Enter:guide","caption:close-and-focus","Space:reopen-fresh","retention:preserve-input"]},null,2)+"\n");
 }
 assert.deepEqual(errors,[]);
 console.log("Official rich Accordion: 4 profiles, descendant spacing/underlines, wrapped anchor navigation, custom-caption input and body retention passed.");
}finally{await browser?.close();await server.close();}
