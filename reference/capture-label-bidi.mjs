import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";

const root=import.meta.dirname,repo=path.resolve(root,".."),artifacts=path.join(repo,"artifacts");
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs"),
 cacheDir:path.join(artifacts,".vite-label-bidi"),optimizeDeps:{entries:["label-bidi.html"]},
 server:{port:4371,strictPort:true}});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||
   "C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:504,height:176},deviceScaleFactor:1});
 const reports=[],errors=[];
 page.on("pageerror",error=>errors.push(error.message));
 for(const style of ["nova","vega"]) for(const mode of ["light","dark"]) {
  await page.goto("http://127.0.0.1:4371/label-bidi.html?style="+style+"&mode="+mode);
  await page.locator("[data-case]").first().waitFor();
  await page.evaluate(()=>document.fonts.ready);
  const cases=await page.locator("[data-case]").evaluateAll(nodes=>nodes.map(caption=>{
   const bounds=caption.getBoundingClientRect();
   const row=caption.parentElement.getBoundingClientRect();
   const text=caption.textContent;
   const clusters=[...new Intl.Segmenter(undefined,{granularity:"grapheme"}).segment(text)]
    .map(({index,segment})=>{
      const range=new Range();
      range.setStart(caption.firstChild,index);
      range.setEnd(caption.firstChild,index+segment.length);
      const box=range.getBoundingClientRect();
      return {segment,x:box.x-bounds.x,width:box.width};
    }).filter(cell=>cell.segment.trim()).sort((a,b)=>a.x-b.x);
   return {id:caption.dataset.case,text,
    direction:caption.closest("section").dir,
    box:[bounds.x,bounds.y,bounds.width,bounds.height],
    relative_x:bounds.x-row.x,clusters};
  }));
  assert.equal(cases.length,8);
  reports.push({style,mode,cases});
  await page.screenshot({path:path.join(artifacts,"browser-label-bidi-"+style+"-"+mode+".png")});
 }
 assert.deepEqual(errors,[]);
 const files=["upstream/base/label.tsx","upstream/styles/nova.css","upstream/styles/vega.css",
  "reference/label-bidi.html","reference/label-bidi.tsx","reference/capture-label-bidi.mjs"];
 const sources=Object.fromEntries(await Promise.all(files.map(async file=>
  [file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
 const {commit}=JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
 await fs.writeFile(path.join(repo,"tests/fixtures/label-bidi-browser.json"),
  JSON.stringify({commit,browser:browser.version(),sources,reports},null,2)+"\n");
 console.log("32 Label mixed-script layout and glyph-order cases captured.");
} finally {await browser?.close();await server.close();}
