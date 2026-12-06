import assert from "node:assert/strict";
import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,artifacts=path.join(root,"../artifacts");
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
async function metrics(page) {
 return page.evaluate(()=>{const canvas=document.createElement("canvas");canvas.width=canvas.height=1;const context=canvas.getContext("2d",{willReadFrequently:true});return [...document.querySelectorAll("[data-testid]")].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);context.clearRect(0,0,1,1);context.fillStyle=s.color;context.fillRect(0,0,1,1);const colorRgb=[...context.getImageData(0,0,1,1).data].slice(0,3);return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},font:s.fontSize,line:s.lineHeight,weight:s.fontWeight,color:s.color,colorRgb,background:s.backgroundColor,padding:s.paddingTop,gap:s.gap,radius:s.borderTopLeftRadius,letterSpacing:s.letterSpacing,border:s.borderTopWidth,role:n.getAttribute("role"),optical:s.fontOpticalSizing,variation:s.fontVariationSettings}})});
}
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const viewport={width:1040,height:1000};
 const page=await browser.newPage({viewport,deviceScaleFactor:1}),errors=[],all=[],layout=[];
 page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"]) {
  await page.goto(`http://127.0.0.1:4185/?scene=empties&style=${style}`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
  const rows=await metrics(page),get=id=>rows.find(r=>r.id===`light-${id}`);
  assert.equal(get("icon-title").font,style==="nova"?"14px":"18px");assert.equal(get("icon-description").line,"22.75px");
  assert.equal(get("icon-media").box.width,style==="nova"?32:40);assert.equal(get("image-media").box.width,64);
  assert.equal(get("plain").border,"0px");assert.equal(get("plain-title").role,null);assert.equal(get("icon-title").optical,"auto");
  await page.screenshot({path:path.join(artifacts,`browser-empty-${style}.png`)});all.push({style,rows});
  // Preserve the unmodified source above and capture an explicit optical-none control.
  await page.addStyleTag({content:"body { font-optical-sizing: none; }"});
  const matched=await metrics(page);assert.equal(matched.find(r=>r.id==="light-icon-title").optical,"none");
  await page.screenshot({path:path.join(artifacts,`browser-empty-layout-${style}.png`)});
  layout.push({style,fontOpticalSizing:"none",rows:matched});
 }
 if(process.env.SHADCN_EMPTY_SCALES) {
  for(const [dpi,scale] of [[100,1],[125,1.25],[150,1.5],[200,2]])for(const style of ["nova","vega"]) {
   const scaled=await browser.newPage({viewport,deviceScaleFactor:scale});
   scaled.on("pageerror",e=>errors.push(e.message));
   await scaled.goto(`http://127.0.0.1:4185/?scene=empties&style=${style}`,{waitUntil:"networkidle"});
   await scaled.evaluate(()=>document.fonts.ready);
   assert.equal(await scaled.evaluate(()=>devicePixelRatio),scale);
   await scaled.screenshot({path:path.join(artifacts,`browser-empty-${style}-${dpi}.png`)});
   await scaled.close();
  }
 }
 assert.deepEqual(errors,[]);
 await fs.writeFile(path.join(artifacts,"browser-empty.json"),JSON.stringify(all,null,2)+"\n");
 await fs.writeFile(path.join(artifacts,"browser-empty-layout.json"),JSON.stringify(layout,null,2)+"\n");
 console.log("Official Empty: six parts, media variants, default optical-auto evidence and explicit optical-none layout condition passed");
}finally{await browser?.close();await server.close()}
