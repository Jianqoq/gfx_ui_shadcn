import {createServer} from "vite";
import {chromium} from "playwright-core";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import assert from "node:assert/strict";
import "./generate.mjs";
const repo=path.resolve(import.meta.dirname,".."), artifacts=path.join(repo,"artifacts");
await fs.mkdir(artifacts,{recursive:true});
const server=await createServer({root:import.meta.dirname,configFile:path.join(import.meta.dirname,"vite.config.mjs"),
 cacheDir:path.join(artifacts,".vite-card-alignment"), optimizeDeps:{entries:[path.join(import.meta.dirname,"card-alignment.html")]},
 server:{port:4231,strictPort:true}});await server.listen();
let browser;
try {
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:480,height:380},deviceScaleFactor:1});
 const reports=[],errors=[];page.on("pageerror",error=>errors.push(error.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  await page.goto(`http://127.0.0.1:4231/card-alignment.html?style=${style}&mode=${mode}`);
  await page.getByTestId("card").waitFor();await page.evaluate(()=>document.fonts.ready);
  const original=await page.getByTestId("card").elementHandle(), phases=[];
  for(const [phase,action,expected] of [["initial",null,"center"],["left","left","left"],["right","right","right"],
    ["center","center","center"],["default_rtl","clear","right"],["default_ltr","ltr","left"]]) {
   if(action)await page.getByTestId(action).click();
   await page.mouse.move(460,360);
   await page.evaluate(()=>Promise.all(document.getAnimations().map(animation=>animation.finished.catch(()=>{}))));
   const state=await page.evaluate(()=>{
    const box=rect=>({x:rect.x,y:rect.y,width:rect.width,height:rect.height});
    return {rows:[...document.querySelectorAll("[data-text]")].map(node=>{
     const range=document.createRange();range.selectNodeContents(node);
     const computed=getComputedStyle(node),dir=computed.direction;
     const align=computed.textAlign==="start"?(dir==="rtl"?"right":"left"):computed.textAlign;
     return {part:node.dataset.text,align,font_size:parseFloat(computed.fontSize),box:box(node.getBoundingClientRect()),range:box(range.getBoundingClientRect())};
    }),boxes:["card","header","title","description","content","footer"].map(id=>({
     id,box:box(document.querySelector(`[data-testid="${id}"]`).getBoundingClientRect())}))};
   });
   assert.equal(state.rows.length,4);for(const row of state.rows)assert.equal(row.align,expected);
   assert.equal(await original.evaluate(node=>node===document.querySelector('[data-testid="card"]')),true);
   await page.screenshot({path:path.join(artifacts,`browser-card-alignment-${style}-${mode}-${phase}.png`)});
   phases.push({phase,...state});
  }
  reports.push({style,mode,phases});await original.dispose();
 }
 assert.deepEqual(errors,[]);
 const sources=Object.fromEntries(await Promise.all(["upstream/base/card.tsx"].map(async file=>
  [file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
 const {commit}=JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
 await fs.writeFile(path.join(repo,"tests/fixtures/card-alignment-browser.json"),JSON.stringify({
  commit,browser:browser.version(),sources,reports},null,2)+"\n");
 console.log("24 retained source Card alignment states verified in Chromium.");
}finally{await browser?.close();await server.close();}
