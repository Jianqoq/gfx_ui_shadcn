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
 cacheDir:path.join(artifacts,"progress-reading-vite"),optimizeDeps:{entries:["progress-reading.html"],include:["@base-ui/react/progress"]},
 server:{port:4197,strictPort:true}});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:840,height:600},deviceScaleFactor:1}),errors=[];
 page.on("pageerror",e=>errors.push(e.message));
 const profiles=[];
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  await page.goto("http://127.0.0.1:4197/progress-reading.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>Promise.all([document.fonts.load("400 14px Inter"),document.fonts.load("500 14px Inter")]));
  await page.waitForFunction(()=>document.querySelector("[data-testid=offset-middle]")?.getAttribute("aria-labelledby"));
  const rows=await page.locator("[data-testid]").evaluateAll(nodes=>nodes.map(node=>{
   const track=node.querySelector("[data-slot=progress-track]"),indicator=node.querySelector("[data-slot=progress-indicator]");
   const value=node.querySelector("[data-slot=progress-value]");
   const raw=node.getAttribute("aria-valuenow"),min=Number(node.getAttribute("aria-valuemin")),max=Number(node.getAttribute("aria-valuemax"));
   const numeric=raw==null?null:Number(raw),percent=Number.isFinite(numeric)&&numeric!==null?(numeric-min)*100/(max-min):null;
   const encode=n=>Number.isFinite(n)?n:n==null?null:String(n);
   const box=element=>{const b=element.getBoundingClientRect();return{x:b.x,y:b.y,width:b.width,height:b.height};};
   return {id:node.dataset.testid,value:encode(numeric),min,max,percent:encode(percent),
    status:node.hasAttribute("data-complete")?"complete":node.hasAttribute("data-progressing")?"progressing":"indeterminate",
    text:value?.textContent??null,value_text:node.getAttribute("aria-valuetext"),
    labelled:!!node.getAttribute("aria-labelledby"),box:box(node),track:box(track),indicator:box(indicator),
    indicator_inline_width:indicator.style.width};
  }));
  await page.screenshot({path:path.join(artifacts,"browser-progress-reading-"+style+"-"+mode+".png"),fullPage:true});
  profiles.push({style,mode,rows});
 }
 assert.deepEqual(errors,[]);
 const paths=["upstream/base/progress.tsx","upstream/styles/nova.css","upstream/styles/vega.css",
  "reference/node_modules/@base-ui/react/progress/root/ProgressRoot.js",
  "reference/node_modules/@base-ui/react/progress/indicator/ProgressIndicator.js",
  "reference/node_modules/@base-ui/react/progress/value/ProgressValue.js",
  "reference/node_modules/@base-ui/react/utils/formatNumber.js",
  "reference/node_modules/@base-ui/react/utils/valueToPercent.js",
  "tests/fixtures/progress-reading-cases.json","reference/progress-reading.tsx","reference/capture-progress-reading.mjs","assets/Inter.ttf"];
 const sources=Object.fromEntries(await Promise.all(paths.map(async relative=>[relative,createHash("sha256").update(await fs.readFile(path.join(root,"..",relative))).digest("hex")])));
 const result={browser:browser.version(),sources,profiles};
 await fs.writeFile(path.join(root,"../tests/fixtures/progress-reading-browser.json"),JSON.stringify(result,null,2)+"\n");
 console.log(JSON.stringify({browser:browser.version(),profiles:profiles.length,readings:profiles[0].rows.length,sources:Object.keys(sources).length}));
}finally{await browser?.close();await server.close();}
