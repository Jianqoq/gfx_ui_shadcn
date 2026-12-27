import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import vm from "node:vm";
import {createHash} from "node:crypto";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";
const root=import.meta.dirname,artifacts=path.join(root,"../artifacts");
await fs.mkdir(artifacts,{recursive:true});
const official=await fs.readFile(path.join(root,"node_modules/@base-ui/react/progress/root/ProgressRoot.js"),"utf8");
const body=official.match(/function getDefaultAriaValueText\([^]*?\n}\n/)?.[0];
assert(body,"pinned default aria helper not found");
// Execute the verbatim pinned private helper; no rewritten native-derived expectations.
const aria=vm.runInNewContext("("+body+")"),encode=n=>n===null?null:Object.is(n,-0)?"-0":Number.isFinite(n)?n:String(n);
const fallback=[];
for(const value of [null,0,-0,2.5,1e-7,1e21,NaN,Infinity,-Infinity])for(const formatted of ["","ready"]) {
 fallback.push({value:encode(value),formatted,expected:aria(formatted,value)});
}
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs"),
 cacheDir:path.join(artifacts,"progress-domain-vite"),optimizeDeps:{entries:["progress-domain.html"],include:["@base-ui/react/progress"]},
 server:{port:4199,strictPort:true}});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:840,height:660},deviceScaleFactor:1}),errors=[],profiles=[];
 page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  await page.goto("http://127.0.0.1:4199/progress-domain.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>Promise.all([document.fonts.load("400 14px Inter"),document.fonts.load("500 14px Inter")]));
  await page.waitForFunction(()=>document.querySelector("[data-testid=normal]")?.getAttribute("aria-labelledby"));
  const rows=await page.locator("[data-testid]").evaluateAll(nodes=>nodes.map(node=>{
   const input=window.__domainInputs.find(item=>item.id===node.dataset.testid);
   const decode=value=>value===null?null:Number(value);
   const min=decode(input.min),max=decode(input.max),value=decode(input.value);
   const encode=n=>n===null?null:Object.is(n,-0)?"-0":Number.isFinite(n)?n:String(n);
   const box=n=>{const b=n.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
   const track=node.querySelector("[data-slot=progress-track]"),indicator=track.querySelector("[data-slot=progress-indicator]");
   return {id:node.dataset.testid,min:encode(min),max:encode(max),value:encode(value),
    aria_min:node.getAttribute("aria-valuemin"),aria_max:node.getAttribute("aria-valuemax"),aria_now:node.getAttribute("aria-valuenow"),
    percent:encode(Number.isFinite(value)&&value!==null?(value-min)*100/(max-min):null),
    status:node.hasAttribute("data-complete")?"complete":node.hasAttribute("data-progressing")?"progressing":"indeterminate",
    text:node.querySelector("[data-slot=progress-value]").textContent,value_text:node.getAttribute("aria-valuetext"),
    box:box(node),track:box(track),indicator:box(indicator),declared_width:indicator.style.width};
  }));
  await page.screenshot({path:path.join(artifacts,"browser-progress-domain-"+style+"-"+mode+".png"),fullPage:true});
  profiles.push({style,mode,rows});
 }
 assert.deepEqual(errors,[]);
 const paths=["upstream/base/progress.tsx","upstream/styles/nova.css","upstream/styles/vega.css",
 "reference/node_modules/@base-ui/react/progress/root/ProgressRoot.js",
 "reference/node_modules/@base-ui/react/progress/indicator/ProgressIndicator.js",
 "reference/node_modules/@base-ui/react/utils/formatNumber.js",
 "reference/node_modules/@base-ui/react/utils/valueToPercent.js",
 "tests/fixtures/progress-domain-cases.json","reference/progress-domain.tsx","reference/progress-domain.html","reference/capture-progress-domain.mjs","assets/Inter.ttf"];
 const sources=Object.fromEntries(await Promise.all(paths.map(async relative=>[relative,createHash("sha256").update(await fs.readFile(path.join(root,"..",relative))).digest("hex")])));
 await fs.writeFile(path.join(root,"../tests/fixtures/progress-domain-browser.json"),JSON.stringify({browser:browser.version(),sources,profiles,fallback},null,2)+"\n");
 console.log(JSON.stringify({browser:browser.version(),profiles:profiles.length,domains:profiles[0].rows.length,fallback:fallback.length,errors}));
}finally{await browser?.close();await server.close();}
