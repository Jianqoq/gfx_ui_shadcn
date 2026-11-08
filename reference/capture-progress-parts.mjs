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
 cacheDir:path.join(artifacts,"progress-parts-vite"),optimizeDeps:{entries:["progress-parts.html"],include:["@base-ui/react/progress"]},
 server:{port:4198,strictPort:true}});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:840,height:600},deviceScaleFactor:1}),errors=[],profiles=[];
 page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  await page.goto("http://127.0.0.1:4198/progress-parts.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>Promise.all([document.fonts.load("400 14px Inter"),document.fonts.load("500 14px Inter")]));
  await page.waitForFunction(()=>document.querySelector("[data-testid=basic]")?.getAttribute("aria-labelledby"));
  const phases=[];
  for(const phase of ["initial","updated","indeterminate","negative-zero"]) {
   await page.waitForFunction(p=>document.querySelector("main")?.dataset.phase===p,phase);
   // Measurements are settled source layout, separate from the still-open transition gate.
   await page.waitForTimeout(220);
   const nodes=await page.evaluate(()=>{
    for(const root of document.querySelectorAll("[data-testid]")) {
     const id=root.dataset.testid;
     // The Base workaround span may follow the generated Track.
     const tracks=[...root.children].filter(n=>n.getAttribute("data-slot")==="progress-track");
     const generated=tracks.at(-1);
     generated.dataset.capture=id+"-track";
     generated.querySelector("[data-slot=progress-indicator]").dataset.capture=id+"-indicator";
    }
    return [...document.querySelectorAll("[data-capture]")].map(node=>{
     const b=node.getBoundingClientRect();
     return {id:node.dataset.capture,box:{x:b.x,y:b.y,width:b.width,height:b.height},text:node.textContent,
      status:node.hasAttribute("data-complete")?"complete":node.hasAttribute("data-progressing")?"progressing":node.hasAttribute("data-indeterminate")?"indeterminate":null};
    });
   });
   await page.screenshot({path:path.join(artifacts,"browser-progress-parts-"+style+"-"+mode+"-"+phase+".png"),fullPage:true});
   phases.push({phase,nodes});
   if(phase!=="negative-zero")await page.locator("#advance").click();
  }
  profiles.push({style,mode,phases});
 }
 assert.deepEqual(errors,[]);
 const paths=["upstream/base/progress.tsx","upstream/styles/nova.css","upstream/styles/vega.css",
  "reference/node_modules/@base-ui/react/progress/root/ProgressRoot.js",
  "reference/node_modules/@base-ui/react/progress/label/ProgressLabel.js",
  "reference/node_modules/@base-ui/react/utils/useRegisteredLabelId.js",
  "reference/node_modules/@base-ui/react/progress/indicator/ProgressIndicator.js",
  "reference/node_modules/@base-ui/react/progress/value/ProgressValue.js",
  "reference/progress-parts.tsx","reference/progress-parts.html","reference/capture-progress-parts.mjs","assets/Inter.ttf"];
 const sources=Object.fromEntries(await Promise.all(paths.map(async relative=>[relative,createHash("sha256").update(await fs.readFile(path.join(root,"..",relative))).digest("hex")])));
 await fs.writeFile(path.join(root,"../tests/fixtures/progress-parts-browser.json"),JSON.stringify({browser:browser.version(),sources,profiles},null,2)+"\n");
 console.log(JSON.stringify({browser:browser.version(),profiles:profiles.length,phases:profiles[0].phases.length,nodes:profiles[0].phases[0].nodes.length,sourceErrors:errors}));
}finally{await browser?.close();await server.close();}
