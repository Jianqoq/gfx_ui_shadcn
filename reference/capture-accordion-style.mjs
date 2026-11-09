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
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]){
  await page.goto("http://127.0.0.1:4185/accordion-style.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  async function settle(){await page.evaluate(async()=>{const frame=()=>new Promise(requestAnimationFrame);await frame();await frame();const animations=[...document.querySelectorAll("*")].flatMap(n=>n.getAnimations()).filter(a=>a.effect?.getTiming().iterations!==Infinity);await Promise.all(animations.map(a=>a.finished.catch(()=>{})));await frame();await frame();});}
  const states=[];
  async function capture(phase){
   await settle();
   const boxes=await page.evaluate(()=>{
    const inner=document.querySelector('[data-slot="accordion-content"] > div');
    const entries=[...document.querySelectorAll("[data-testid]")].map(n=>({id:n.dataset.testid,n}));
    if(inner)entries.push({id:"inner",n:inner});
    return entries.filter(({n})=>{const b=n.getBoundingClientRect();return b.width>0&&b.height>0;}).map(({id,n})=>{
     const b=n.getBoundingClientRect(),s=getComputedStyle(n);
     return {id,box:{x:b.x,y:b.y,width:b.width,height:b.height},padding:{left:s.paddingLeft,right:s.paddingRight,top:s.paddingTop,bottom:s.paddingBottom},background:s.backgroundColor};
    });
   });
   states.push({phase,boxes});
   await page.screenshot({path:path.join(root,"../artifacts","browser-accordion-style-"+style+"-"+mode+"-"+phase+".png")});
  }
  await page.mouse.move(750,570);await capture("initial");
  const inner=await page.locator('[data-slot="accordion-content"] > div').elementHandle();
  const editor=await page.getByTestId("editor").elementHandle();
  assert.equal(await inner.evaluate(n=>getComputedStyle(n).paddingLeft),"12px");
  assert.equal(await inner.evaluate(n=>getComputedStyle(n).paddingBottom),"4px");
  await page.getByTestId("padding").click();await page.mouse.move(750,570);await capture("roomy");
  assert.equal(await inner.evaluate(n=>getComputedStyle(n).paddingLeft),"28px");
  await page.getByTestId("skin").click();await page.mouse.move(750,570);await capture("alternate-style");
  assert(await inner.evaluate(n=>n===document.querySelector('[data-slot="accordion-content"] > div')));
  assert(await editor.evaluate(n=>n===document.querySelector('[data-testid="editor"]')));
  assert.equal(await inner.evaluate(n=>getComputedStyle(n).paddingBottom),"4px");
  assert.equal(await page.getByTestId("trigger").evaluate(n=>getComputedStyle(n).paddingTop),style==="nova"?"16px":"10px");
  await page.getByTestId("editor").fill("Changed value");
  await page.getByTestId("trigger").click();await settle();
  assert.equal(await page.getByTestId("editor").count(),0);await capture("closed");
  await page.keyboard.press("Space");await page.getByTestId("editor").waitFor();await settle();
  assert.equal(await page.getByTestId("editor").inputValue(),"Fresh value");
  await page.mouse.move(750,570);await capture("reopened");
  assert(await inner.evaluate(n=>n!==document.querySelector('[data-slot="accordion-content"] > div')));
  const fresh=await page.locator('[data-slot="accordion-content"] > div').elementHandle();
  const freshEditor=await page.getByTestId("editor").elementHandle();
  await page.getByTestId("keep").click();await page.getByTestId("editor").fill("Retained value");
  await page.getByTestId("trigger").click();await settle();
  await page.getByTestId("padding").click();await page.mouse.move(750,570);await capture("kept-closed");
  assert.equal(await page.getByTestId("editor").isVisible(),false);
  await page.getByTestId("trigger").click();await settle();
  assert.equal(await page.getByTestId("editor").inputValue(),"Retained value");
  await page.mouse.move(750,570);await capture("retained");
  assert(await fresh.evaluate(n=>n===document.querySelector('[data-slot="accordion-content"] > div')));
  assert(await freshEditor.evaluate(n=>n===document.querySelector('[data-testid="editor"]')));
  assert.equal(await fresh.evaluate(n=>getComputedStyle(n).paddingLeft),"12px");
  await fs.writeFile(path.join(root,"../artifacts","browser-accordion-style-"+style+"-"+mode+".json"),JSON.stringify({states,steps:["padding:retain-owners","trigger-style:retain-owners","default:reopen-fresh","keep:retain-live-styles"]},null,2)+"\n");
 }
 assert.deepEqual(errors,[]);
 console.log("Official Accordion styles: 4 profiles, 7 states, independent inner/outer sizing, live styles, theme changes and default/retained identity passed.");
}finally{await browser?.close();await server.close();}
