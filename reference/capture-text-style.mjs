import {createServer} from "vite";
import {chromium} from "playwright-core";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import assert from "node:assert/strict";
import "./generate.mjs";
const repo=path.resolve(import.meta.dirname,".."),artifacts=path.join(repo,"artifacts");
const opticalNone=process.argv.includes("--optical-none"),suffix=opticalNone?"-optical-none":"";
await fs.mkdir(artifacts,{recursive:true});
const server=await createServer({root:import.meta.dirname,configFile:path.join(import.meta.dirname,"vite.config.mjs"),
 cacheDir:path.join(artifacts,".vite-text-style"),optimizeDeps:{entries:[path.join(import.meta.dirname,"text-style.html")]},
 server:{port:4237,strictPort:true}});await server.listen();
let browser;
try {
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:480,height:300},deviceScaleFactor:1}),reports=[],errors=[];
 const cdp=await page.context().newCDPSession(page);
 await cdp.send("DOM.enable");await cdp.send("CSS.enable");
 page.on("pageerror",error=>errors.push(error.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  await page.goto(`http://127.0.0.1:4237/text-style.html?style=${style}&mode=${mode}`);
  await page.getByTestId("card").waitFor();await page.evaluate(()=>document.fonts.ready);
  // Keep unmodified optical:auto as independent evidence. This separately labelled
  // authored condition isolates leading from the upstream engine's missing opsz input.
  if(opticalNone)await page.locator("main").evaluate(node=>node.style.fontOpticalSizing="none");
  const original=await page.getByTestId("card").elementHandle(),phases=[];
  for(const [phase,action,custom,step] of [
   ["initial",null,false,0],["styled","apply",true,0],["reset","reset",false,0],
   ["restyled","apply",true,0],["palette","palette",true,0],["palette_reset","reset",false,0],
   ["sized","size",false,1],["resized","size",false,2],["child","size",false,3],
   ["small","size",false,4],["small_sized","size",false,5],["size_reset","size",false,6]
  ]) {
   if(action)await page.getByTestId(action).click();
   await page.mouse.move(460,280);
   await page.evaluate(()=>Promise.all(document.getAnimations().map(animation=>animation.finished.catch(()=>{}))));
   const state=await page.evaluate(()=>{
    const box=rect=>({x:rect.x,y:rect.y,width:rect.width,height:rect.height});
    const canvas=document.createElement("canvas");canvas.width=canvas.height=1;
    const paint=canvas.getContext("2d",{willReadFrequently:true});
    const rgb=color=>{paint.clearRect(0,0,1,1);paint.fillStyle=color;paint.fillRect(0,0,1,1);
     return Array.from(paint.getImageData(0,0,1,1).data).slice(0,3);};
    return {rows:[...document.querySelectorAll("[data-text]")].map(node=>{
     const c=getComputedStyle(node);
     return {part:node.dataset.text,family:c.fontFamily.split(",")[0].trim().replaceAll('"',""),
      weight:Number(c.fontWeight),color:rgb(c.color),
      font_size:parseFloat(c.fontSize),line_height:parseFloat(c.lineHeight),box:box(node.getBoundingClientRect())};
    }),boxes:["card","header","title","description","content","label"].map(id=>({
     id,box:box(document.querySelector(`[data-testid="${id}"]`).getBoundingClientRect())}))};
   });
   const {root}=await cdp.send("DOM.getDocument");
   for(const row of state.rows) {
    const {nodeId}=await cdp.send("DOM.querySelector",{nodeId:root.nodeId,selector:`[data-text="${row.part}"]`});
    const {fonts}=await cdp.send("CSS.getPlatformFontsForNode",{nodeId});
    row.fonts=fonts.map(font=>({family:font.familyName,post_script:font.postScriptName}));
    row.fonts.sort((a,b)=>a.family.localeCompare(b.family)||a.post_script.localeCompare(b.post_script));
    assert.equal(row.family,custom?"serif":"Inter");assert.equal(row.weight,custom?700:500);
    const font=step===3?28:step===1||step===5?18:step===2?24:row.part==="title"&&step!==4?16:14;
    assert.equal(row.font_size,font);
    if(custom)assert.deepEqual(row.color,[20,60,180]);
   }
   assert.equal(await original.evaluate(node=>node===document.querySelector('[data-testid="card"]')),true);
   await page.screenshot({path:path.join(artifacts,`browser-text-style${suffix}-${style}-${mode}-${phase}.png`)});
   phases.push({phase,...state});
  }
  reports.push({style,mode,phases});await original.dispose();
 }
 assert.deepEqual(errors,[]);
 const sources=Object.fromEntries(await Promise.all(["upstream/base/card.tsx","upstream/base/label.tsx"].map(async file=>
  [file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
 const {commit}=JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
 await fs.writeFile(path.join(repo,`tests/fixtures/text-style-browser${suffix}.json`),JSON.stringify({
  commit,browser:browser.version(),condition:opticalNone?"optical-none":"default-auto",sources,reports},null,2)+"\n");
 console.log(`48 retained source authored root/child font states verified in Chromium (${opticalNone?"optical-none":"default-auto"}).`);
}finally{await browser?.close();await server.close();}
