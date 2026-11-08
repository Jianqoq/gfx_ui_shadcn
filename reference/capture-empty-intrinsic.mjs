import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";

const root=import.meta.dirname,artifacts=path.join(root,"../artifacts");
await fs.mkdir(artifacts,{recursive:true});
const server=await createServer({
 root,configFile:path.join(root,"vite.config.mjs"),
 cacheDir:path.join(artifacts,"empty-intrinsic-vite"),
 optimizeDeps:{entries:["empty-intrinsic.html"]},
 server:{port:4197,strictPort:true},
});
let browser;
const all=[];
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:600,height:600},deviceScaleFactor:1}),errors=[];
 page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  await page.goto("http://127.0.0.1:4197/empty-intrinsic.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  await page.waitForFunction(()=>typeof window.emptyIntrinsicPhase==="function");
  const phases=[];
  for(const phase of ["idle","icon","restored","swap"]) {
   await page.evaluate(phase=>window.emptyIntrinsicPhase(phase),phase);
   await page.waitForFunction(phase=>document.querySelector("main").dataset.phase===phase,phase);
   await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
   const rows=await page.locator("[data-testid]").evaluateAll(nodes=>nodes.map(node=>{
    const b=node.getBoundingClientRect();
    return{id:node.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height}};
   }));
   const natural=rows.find(row=>row.id==="natural-svg").box;
   const size=phase==="icon"?(style==="nova"?16:24):null;
   assert.equal(natural.width,size??(phase==="swap"?10.5:24));
   assert.equal(natural.height,size??(phase==="swap"?21:12));
   await page.screenshot({path:path.join(artifacts,"browser-empty-intrinsic-"+style+"-"+mode+"-"+phase+".png")});
   phases.push({phase,rows});
  }
  all.push({style,mode,browser:browser.version(),phases});
 }
 assert.deepEqual(errors,[]);
 await fs.writeFile(path.join(artifacts,"browser-empty-intrinsic.json"),JSON.stringify(all,null,2)+"\n");
 console.log(JSON.stringify({windows:all.length,phases:all.reduce((n,x)=>n+x.phases.length,0),boxes:all.reduce((n,x)=>n+x.phases.reduce((n,p)=>n+p.rows.length,0),0),browser:browser.version()}));
}finally{await browser?.close();await server.close();}
