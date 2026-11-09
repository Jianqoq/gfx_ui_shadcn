import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname;
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});
let browser;
const phases=[
 ["rtl-auto",null,"rtl / auto / vertical","rtl"],
 ["ltr-auto","context","ltr / auto / vertical","ltr"],
 ["ltr-explicit","override","ltr / ltr / vertical","ltr"],
 ["rtl-context-ltr-layout","context","rtl / ltr / vertical","ltr"],
 ["rtl-explicit","override","rtl / rtl / vertical","rtl"],
 ["horizontal","orientation","rtl / rtl / horizontal","rtl"],
 ["horizontal-auto","override","rtl / auto / horizontal","rtl"],
];
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:640,height:620},deviceScaleFactor:1});
 const errors=[];page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]){
  await page.goto("http://127.0.0.1:4185/accordion-direction.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  const evidence=[];
  for(const [phase,action,status,direction] of phases){
   if(action)await page.getByTestId(action).click();
   await page.getByTestId("status").getByText(status,{exact:true}).waitFor();
   await page.mouse.move(630,610);
   await page.evaluate(async()=>{for(const n of document.querySelectorAll("*"))for(const a of n.getAnimations())a.finish();await new Promise(requestAnimationFrame);});
   const snapshot=await page.evaluate(()=>{
    const entries=[...document.querySelectorAll("[data-testid]")].filter(n=>n.getBoundingClientRect().width>0).map(n=>{
     const b=n.getBoundingClientRect(),s=getComputedStyle(n);
     return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},direction:s.direction,textAlign:s.textAlign,fontSize:s.fontSize,fontWeight:s.fontWeight,lineHeight:s.lineHeight};
    });
    for(const trigger of document.querySelectorAll("[data-slot=accordion-trigger]")){
     const icon=[...trigger.querySelectorAll("svg")].find(n=>getComputedStyle(n).display!=="none"),b=icon.getBoundingClientRect();
     entries.push({id:"icon-"+trigger.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height}});
    }
    return entries;
   });
   const byId=Object.fromEntries(snapshot.map(n=>[n.id,n]));
   assert.equal(byId.accordion.direction,direction);
   assert.equal(byId["trigger-first"].textAlign,"left");
   assert.equal(byId["trigger-first"].fontSize,"14px");
   assert.equal(byId["trigger-first"].fontWeight,"500");
   assert.equal(byId["trigger-first"].lineHeight,"20px");
   assert.equal(byId.sibling.direction,"ltr");
   assert.equal(byId.alpha.box.x>byId.beta.box.x,direction==="rtl");
   assert.equal(await page.getByTestId("context-probe").textContent(),"Context "+status.split(" / ")[0]);
   const first=page.getByTestId("trigger-first");
   await first.focus();
   const keys=["ArrowRight","ArrowLeft","ArrowDown","ArrowUp","Home","End"];
   for(const key of keys){await page.keyboard.press(key);assert(await first.evaluate(n=>n===document.activeElement),phase+":"+key);}
   await page.keyboard.press("Tab");assert(await page.getByTestId("trigger-second").evaluate(n=>n===document.activeElement));
   await page.keyboard.press("Tab");const disabled=page.getByTestId("trigger-disabled");assert(await disabled.evaluate(n=>n===document.activeElement));
   await page.keyboard.press("Space");assert.equal(await disabled.getAttribute("aria-expanded"),"false");
   await disabled.evaluate(n=>n.blur());await page.waitForTimeout(180);
   await page.screenshot({path:path.join(root,"../artifacts","browser-accordion-direction-"+style+"-"+mode+"-"+phase+".png")});
   evidence.push({phase,status,boxes:snapshot,keys:[...keys,"Tab:second","Tab:disabled","Space:disabled-closed"]});
  }
  await fs.writeFile(path.join(root,"../artifacts","browser-accordion-direction-"+style+"-"+mode+".json"),JSON.stringify(evidence,null,2)+"\n");
 }
 assert.deepEqual(errors,[]);
 console.log("Official Accordion direction: 28 states, 252 keyboard checks, live context/dir separation and physical text-left passed.");
}finally{await browser?.close();await server.close();}
