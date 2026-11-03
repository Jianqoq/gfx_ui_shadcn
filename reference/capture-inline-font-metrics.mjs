// Actual font-fragment versus line-box metrics; no replacement component implementation.
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname;
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:760,height:540},deviceScaleFactor:1});
 await page.goto("http://127.0.0.1:4185/?scene=inline-descriptions&style=nova&mode=light&case=links",{waitUntil:"networkidle"});
 await page.evaluate(()=>document.fonts.ready);
 const result=await page.evaluate(()=>{
  const family=getComputedStyle(document.querySelector('[data-testid="description"]')).fontFamily;
  const box=r=>({x:r.x,y:r.y,width:r.width,height:r.height});
  const rows=[];
  for(const size of [10,12,14,18,22,32])for(const weight of [400,600])for(const nestedSize of [null,size+4]){
   const p=document.createElement("p");
   Object.assign(p.style,{position:"absolute",left:"24px",top:"24px",margin:"0",padding:"0",fontFamily:family,fontSize:size+"px",lineHeight:size*1.5+"px",fontWeight:String(weight),width:"500px"});
   const a=document.createElement("a");a.href="#test";
   if(nestedSize){const child=document.createElement("span");child.style.fontSize=nestedSize+"px";child.textContent="Hgpx";a.append(child);}
   else a.textContent="Hgpx";
   const baseline=document.createElement("i");Object.assign(baseline.style,{display:"inline-block",width:"0",height:"0",verticalAlign:"baseline"});
   p.append(a,baseline);document.body.append(p);
   const canvas=document.createElement("canvas"),context=canvas.getContext("2d");context.font=getComputedStyle(a).font;
   const metrics=context.measureText("Hgpx");
   rows.push({size,weight,nestedSize,font:context.font,line:size*1.5,paragraph:box(p.getBoundingClientRect()),anchor:box(a.getBoundingClientRect()),baseline:baseline.getBoundingClientRect().top,
     fontAscent:metrics.fontBoundingBoxAscent,fontDescent:metrics.fontBoundingBoxDescent,emAscent:metrics.emHeightAscent??null,emDescent:metrics.emHeightDescent??null});
   p.remove();
  }
  return {family,rows};
 });
 await fs.writeFile(path.join(root,"../tests/fixtures/inline-font-metrics-browser.json"),JSON.stringify(result,null,2)+"\n");
 console.log(JSON.stringify(result,null,2));
}finally{await browser?.close();await server.close();}
