import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";
const root=import.meta.dirname,artifacts=path.join(root,"../artifacts");
await fs.mkdir(artifacts,{recursive:true});
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs"),
 cacheDir:path.join(artifacts,"progress-overlap-vite"),optimizeDeps:{entries:["progress-overlap.html"],include:["@base-ui/react/progress"]},
 server:{port:4206,strictPort:true}});
let browser;
try{
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:360,height:80},deviceScaleFactor:1}),errors=[],profiles=[];
 page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]){
  await page.goto("http://127.0.0.1:4206/progress-overlap.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.waitForFunction(()=>document.querySelector("[data-capture]")?.getAttribute("aria-labelledby"));
  const frames=[];
  for(let phase=0;phase<4;phase++){
   if(phase)await page.evaluate(()=>window.advanceOverlap());
   const report=await page.evaluate(()=>{
    const root=document.querySelector("[data-capture]"),box=n=>{const r=n.getBoundingClientRect();return{x:r.x,y:r.y,width:r.width,height:r.height};};
    return {phase:window.overlapPhase,children:[...root.children].filter(n=>n.hasAttribute("data-slot")).map(n=>n.getAttribute("data-slot")),
     boxes:Object.fromEntries(["progress","progress-label","progress-track","progress-indicator"].map(slot=>[slot,box(slot==="progress"?root:root.querySelector("[data-slot="+slot+"]"))])),
     hits:[40,240].map(x=>({point:{x,y:40},slot:document.elementFromPoint(x,40).closest("[data-slot]").getAttribute("data-slot")}))};
   });
   const wanted=phase%2?["progress-label","progress-label"]:["progress-indicator","progress-track"];
   assert.deepEqual(report.hits.map(h=>h.slot),wanted);
   assert.equal(report.children.at(-1),"progress-track");
   frames.push(report);
   await page.screenshot({path:path.join(artifacts,"browser-progress-overlap-"+style+"-"+mode+"-"+phase+".png"),fullPage:true});
  }
  profiles.push({style,mode,frames});
 }
 assert.deepEqual(errors,[]);
 const paths=["upstream/base/progress.tsx","upstream/styles/nova.css","upstream/styles/vega.css",
 "reference/node_modules/@base-ui/react/progress/root/ProgressRoot.js","reference/node_modules/@base-ui/react/progress/indicator/ProgressIndicator.js",
 "reference/generate.mjs","reference/generated/components/progress.tsx","reference/generated/nova/progress.tsx","reference/generated/vega/progress.tsx",
 "reference/progress-overlap.tsx","reference/progress-overlap.html","reference/capture-progress-overlap.mjs"];
 const sources=Object.fromEntries(await Promise.all(paths.map(async relative=>[relative,createHash("sha256").update(await fs.readFile(path.join(root,"..",relative))).digest("hex")])));
 await fs.writeFile(path.join(root,"../tests/fixtures/progress-overlap-browser.json"),JSON.stringify({browser:browser.version(),sources,profiles},null,2)+"\n");
 console.log(JSON.stringify({profiles:profiles.length,phases:4,pointer_targets:32,errors}));
}finally{await browser?.close();await server.close();}
