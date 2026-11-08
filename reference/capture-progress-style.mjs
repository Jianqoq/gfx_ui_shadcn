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
 cacheDir:path.join(artifacts,"progress-style-vite"),optimizeDeps:{entries:["progress-style.html"],include:["@base-ui/react/progress"]},
 server:{port:4199,strictPort:true}});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:688,height:328},deviceScaleFactor:1}),errors=[],profiles=[];
 page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  await page.goto("http://127.0.0.1:4199/progress-style.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>Promise.all([document.fonts.load("400 14px Inter"),document.fonts.load("500 14px Inter")]));
  await page.waitForFunction(()=>document.querySelector("[data-group=theme]")?.getAttribute("aria-labelledby"));
  const phases=[];
  for(const phase of ["zero","width","token"]) {
   if(phase!=="zero")await page.locator("#advance").evaluate(node=>node.click());
   await page.waitForFunction(expected=>document.querySelector("main")?.dataset.phase===expected,phase);
   await page.evaluate(async()=>{document.querySelector("[data-slot=progress-indicator]").getBoundingClientRect();
    await Promise.all(document.getAnimations().map(animation=>animation.finished.catch(()=>{})));});
   const rows=await page.locator(".case").evaluateAll(nodes=>nodes.flatMap(node=>{
    const group=node.dataset.group,parts=["root","label","value","track","indicator"];
    return parts.map(part=>{
     const target=part==="root"?node:node.querySelector("[data-slot=progress-"+part+"]");
     const b=target.getBoundingClientRect(),s=getComputedStyle(target);
     return {id:group+"-"+part,box:{x:b.x,y:b.y,width:b.width,height:b.height},
      border_width:parseFloat(s.borderTopWidth),border_color:s.borderTopColor};
    });
   }));
   await page.screenshot({path:path.join(artifacts,"browser-progress-style-"+style+"-"+mode+"-"+phase+".png"),fullPage:true});
   phases.push({phase,rows});
  }
  profiles.push({style,mode,phases});
 }
 assert.deepEqual(errors,[]);
 const paths=["upstream/base/progress.tsx","upstream/styles/nova.css","upstream/styles/vega.css",
  "upstream/build/base-registry.ts","upstream/build/shadcn-tailwind-4.23.0.css",
  "reference/node_modules/@base-ui/react/progress/root/ProgressRoot.js",
  "reference/node_modules/@base-ui/react/progress/indicator/ProgressIndicator.js",
  "reference/progress-style.tsx","reference/progress-style.html","reference/capture-progress-style.mjs","assets/Inter.ttf"];
 const sources=Object.fromEntries(await Promise.all(paths.map(async relative=>[relative,createHash("sha256").update(await fs.readFile(path.join(root,"..",relative))).digest("hex")])));
 await fs.writeFile(path.join(root,"../tests/fixtures/progress-style-browser.json"),JSON.stringify({browser:browser.version(),sources,profiles},null,2)+"\n");
 console.log(JSON.stringify({browser:browser.version(),profiles:profiles.length,phases:profiles[0].phases.length,parts:profiles[0].phases[0].rows.length,errors}));
}finally{await browser?.close();await server.close();}
