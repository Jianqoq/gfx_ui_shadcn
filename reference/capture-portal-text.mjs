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
 const page=await browser.newPage({viewport:{width:900,height:600},deviceScaleFactor:1});
 const profiles=[],errors=[];page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]){
  await page.goto("http://127.0.0.1:4185/portal-text-inheritance.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  const states=[];
  for(const phase of ["default","logical","body","local","hidden","reset"]){
   await page.getByTestId(phase).click();
   await page.mouse.move(890,590);
   await page.evaluate(async()=>{await new Promise(requestAnimationFrame);await new Promise(requestAnimationFrame)});
   const rows=await page.locator('[data-testid="logical-owner"],[data-testid="physical-root"],[data-testid="floating-footer"],[data-testid="floating-text"]').evaluateAll(ns=>Object.fromEntries(ns.map(n=>{
    const s=getComputedStyle(n),b=n.getBoundingClientRect(),canvas=document.createElement("canvas");canvas.width=canvas.height=1;const context=canvas.getContext("2d");context.fillStyle=s.color;context.fillRect(0,0,1,1);const rgba=Array.from(context.getImageData(0,0,1,1).data);
    return [n.getAttribute("data-testid"),{box:{x:b.x,y:b.y,width:b.width,height:b.height},fontSize:parseFloat(s.fontSize),lineHeight:parseFloat(s.lineHeight),weight:Number(s.fontWeight),family:s.fontFamily,color:s.color,rgba,align:s.textAlign,display:s.display}];
   })));
   assert.equal(rows["floating-text"].fontSize,phase==="local"?22:phase==="body"||phase==="hidden"?18:14);
   assert.ok(rows["floating-text"].box.height>0,"logical owner hid physical Portal");
   if(phase==="hidden")assert.equal(rows["logical-owner"].box.height,0);
   states.push({phase,rows});
   await page.screenshot({path:path.join(root,"../artifacts","browser-portal-text-"+style+"-"+mode+"-"+phase+".png")});
  }
  profiles.push({style,mode,states});
 }
 assert.deepEqual(errors,[]);
 await fs.writeFile(path.join(root,"../tests/fixtures/portal-text-browser.json"),JSON.stringify(profiles,null,2)+"\n");
 console.log(JSON.stringify({profiles:profiles.length,states:profiles.reduce((n,p)=>n+p.states.length,0)}));
}finally{await browser?.close();await server.close();}
