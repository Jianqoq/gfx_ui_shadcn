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
 cacheDir:path.join(artifacts,"progress-transition-vite"),optimizeDeps:{entries:["progress-transition.html"],include:["@base-ui/react/progress"]},
 server:{port:4199,strictPort:true}});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:840,height:300},deviceScaleFactor:1}),errors=[],profiles=[];
 page.on("pageerror",e=>errors.push(e.message));
 const rows=()=>page.locator("[data-capture]").evaluateAll(nodes=>nodes.map(node=>{
  const box=n=>{const b=n.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
  const indicator=node.querySelector("[data-slot=progress-indicator]"),s=getComputedStyle(indicator);
  return {id:node.dataset.capture,box:box(node),track:box(node.querySelector("[data-slot=progress-track]")),indicator:box(indicator),
   color:s.backgroundColor,opacity:Number(s.opacity),radius:s.borderTopLeftRadius,value_text:node.getAttribute("aria-valuetext")};
 }));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  await page.goto("http://127.0.0.1:4199/progress-transition.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>Promise.all([document.fonts.load("400 14px Inter"),document.fonts.load("500 14px Inter")]));
  await page.waitForFunction(()=>document.querySelector("[data-capture=default]")?.getAttribute("aria-labelledby"));
  const initial=await rows(),frames=[];
  await page.evaluate(()=>{
   window.advanceProgress();
   document.querySelector("[data-slot=progress-indicator]").getBoundingClientRect();
   window.progressAnimations=document.getAnimations();
   for(const animation of window.progressAnimations)animation.pause();
  });
  const animations=await page.evaluate(()=>window.progressAnimations.map(animation=>({property:animation.transitionProperty,...animation.effect.getTiming()})));
  assert(animations.some(a=>a.property==="width"));
  assert(animations.some(a=>a.property==="background-color"));
  for(const time of [0,37.5,75,112.5,150]) {
   await page.evaluate(time=>{for(const animation of window.progressAnimations)animation.currentTime=time;},time);
   const observed=await rows();
   await page.screenshot({path:path.join(artifacts,"browser-progress-transition-"+style+"-"+mode+"-"+time+".png"),fullPage:true});
   frames.push({time,rows:observed});
  }
  profiles.push({style,mode,initial,animations,frames});
 }
 assert.deepEqual(errors,[]);
 const paths=["upstream/base/progress.tsx","upstream/styles/nova.css","upstream/styles/vega.css","upstream/build/shadcn-tailwind-4.23.0.css",
 "reference/node_modules/@base-ui/react/progress/root/ProgressRoot.js","reference/node_modules/@base-ui/react/progress/indicator/ProgressIndicator.js",
 "reference/progress-transition.tsx","reference/progress-transition.html","reference/capture-progress-transition.mjs","assets/Inter.ttf"];
 const sources=Object.fromEntries(await Promise.all(paths.map(async relative=>[relative,createHash("sha256").update(await fs.readFile(path.join(root,"..",relative))).digest("hex")])));
 await fs.writeFile(path.join(root,"../tests/fixtures/progress-transition-browser.json"),JSON.stringify({browser:browser.version(),sources,profiles},null,2)+"\n");
 console.log(JSON.stringify({browser:browser.version(),profiles:profiles.length,frames:profiles[0].frames.length,errors}));
}finally{await browser?.close();await server.close();}
