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
 cacheDir:path.join(artifacts,"progress-matching-vite"),optimizeDeps:{entries:["progress-matching.html"],include:["@base-ui/react/progress"]},
 server:{port:4205,strictPort:true}});
let browser;
try{
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:840,height:500},deviceScaleFactor:1}),errors=[],profiles=[];
 page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]){
  await page.goto("http://127.0.0.1:4205/progress-matching.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>Promise.all([document.fonts.load("400 14px Inter"),document.fonts.load("500 14px Inter")]));
  await page.waitForFunction(()=>document.querySelector("[data-capture]")?.getAttribute("aria-labelledby"));
  const frames=[];
  for(let index=0;index<4;index++){
   if(index)await page.evaluate(()=>window.advanceMatching());
   await page.waitForFunction(()=>document.getAnimations().every(a=>a.playState==="finished"));
   const frame=await page.locator("[data-capture]").evaluateAll(nodes=>{
    const box=n=>{const b=n.getBoundingClientRect();return{x:b.x,y:b.y,width:b.width,height:b.height};};
    return {phase:window.matchingPhase,rows:nodes.map(n=>({case_name:n.dataset.capture,bits:n.dataset.bits||null,
     text:n.querySelector("[data-slot=progress-value]").textContent,value_text:n.getAttribute("aria-valuetext"),
     box:box(n),track:box(n.querySelector("[data-slot=progress-track]")),indicator:box(n.querySelector("[data-slot=progress-indicator]"))}))};
   });
   frames.push(frame);
   await page.screenshot({path:path.join(artifacts,"browser-progress-matching-"+style+"-"+mode+"-"+frame.phase+".png"),fullPage:true});
  }
  profiles.push({style,mode,frames});
 }
 assert.deepEqual(errors,[]);
 const paths=["upstream/base/progress.tsx","upstream/styles/nova.css","upstream/styles/vega.css",
  "reference/node_modules/@base-ui/react/progress/root/ProgressRoot.js","reference/node_modules/@base-ui/react/progress/indicator/ProgressIndicator.js","reference/node_modules/@base-ui/react/utils/valueToPercent.js","reference/node_modules/@base-ui/react/progress/value/ProgressValue.js",
  "reference/node_modules/@base-ui/react/utils/formatNumber.mjs","reference/node_modules/@base-ui/react/utils/stringifyLocale.mjs","reference/generate.mjs","reference/generated/components/progress.tsx","reference/generated/nova/progress.tsx","reference/generated/vega/progress.tsx","reference/progress-matching.tsx","reference/progress-matching.html","reference/capture-progress-matching-view.mjs","assets/Inter.ttf"];
 const sources=Object.fromEntries(await Promise.all(paths.map(async relative=>[relative,createHash("sha256").update(await fs.readFile(path.join(root,"..",relative))).digest("hex")])));
 await fs.writeFile(path.join(root,"../tests/fixtures/progress-matching-view-browser.json"),JSON.stringify({browser:browser.version(),sources,profiles},null,2)+"\n");
 console.log(JSON.stringify({profiles:profiles.length,frames:4,cases:8,errors}));
}finally{await browser?.close();await server.close();}
