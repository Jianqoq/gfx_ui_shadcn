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
  await page.goto("http://127.0.0.1:4185/card-portal.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  const states=[];
  for(const phase of ["default","small","spacing"]){
   if(phase!=="default")await page.getByTestId(phase).click();
   await page.mouse.move(890,590);
   await page.evaluate(async()=>{await new Promise(requestAnimationFrame);await new Promise(requestAnimationFrame)});
   const rows=await page.locator("[data-testid]").evaluateAll(ns=>Object.fromEntries(ns.map(n=>{
    const s=getComputedStyle(n),b=n.getBoundingClientRect();
    return [n.getAttribute("data-testid"),{box:{x:b.x,y:b.y,width:b.width,height:b.height},padding:{top:parseFloat(s.paddingTop),right:parseFloat(s.paddingRight),bottom:parseFloat(s.paddingBottom),left:parseFloat(s.paddingLeft)},fontSize:parseFloat(s.fontSize),gridColumns:s.gridTemplateColumns,gridRows:s.gridTemplateRows}];
   })));
   assert.equal(rows["floating-footer"].padding.left,0);
   assert.equal(rows["floating-title"].fontSize,16);
   assert.equal(rows["inner-title"].fontSize,16);
   states.push({phase,rows});
   await page.screenshot({path:path.join(root,"../artifacts","browser-card-portal-"+style+"-"+mode+"-"+phase+".png")});
  }
  profiles.push({style,mode,states});
 }
 assert.deepEqual(errors,[]);
 await fs.writeFile(path.join(root,"../tests/fixtures/card-portal-browser.json"),JSON.stringify(profiles,null,2)+"\n");
 console.log(JSON.stringify({profiles:profiles.length,states:profiles.reduce((n,p)=>n+p.states.length,0)}));
}finally{await browser?.close();await server.close();}
