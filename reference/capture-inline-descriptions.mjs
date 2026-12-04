import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";
const root=import.meta.dirname;
const browserFixture=path.join(root,"../tests/fixtures/inline-descriptions-browser.json");
const verify=process.argv.includes("--verify");
const cases=JSON.parse(await fs.readFile(path.join(root,"../tests/fixtures/inline-description-cases.json"),"utf8"));
const server=await createServer({
 root,configFile:path.join(root,"vite.config.mjs"),
 cacheDir:path.join(root,"../artifacts/.vite-inline-descriptions"),
 optimizeDeps:{entries:["index.html"]},
 server:{watch:null},
});
let browser;
async function settle(page){await page.clock.runFor(200);await page.evaluate(()=>{for(const a of document.getAnimations())a.finish();});}
async function read(page){return page.evaluate(()=>{
 const p=document.querySelector('[data-testid="description"]');
 const box=r=>({x:r.x,y:r.y,width:r.width,height:r.height});
 const s=getComputedStyle(p);
 return {box:box(p.getBoundingClientRect()),line:s.lineHeight,scroll:p.scrollTop,scrollHeight:p.scrollHeight,
  text:p.textContent,selection:window.getSelection().toString(),count:Number(document.querySelector('[data-testid="count"]').textContent),
  active:document.activeElement?.getAttribute("data-testid"),
  links:Array.from(p.querySelectorAll("a")).map(a=>{
   const s=getComputedStyle(a);return {id:a.dataset.testid,text:a.textContent,box:box(a.getBoundingClientRect()),
    fragments:Array.from(a.getClientRects()).map(box),color:s.color,decoration:s.textDecorationLine,offset:s.textUnderlineOffset,
    focused:document.activeElement===a};
  })};
 });}
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const reports=[],errors=[];
 for(const style of ["nova","vega"])for(const mode of ["light","dark"])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:760,height:540},deviceScaleFactor:1});
  page.on("pageerror",e=>errors.push(e.message));await page.clock.install();
  await page.goto("http://127.0.0.1:4185/?scene=inline-descriptions&style="+style+"&mode="+mode+"&case="+spec.name,{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);await page.mouse.move(740,520);await settle(page);
  const phases=[];
  async function record(op){const frame="artifacts/browser-inline-description-"+style+"-"+mode+"-"+spec.name+"-"+op+".png";
   await page.screenshot({path:path.join(root,"..",frame)});phases.push({op,state:await read(page),frame});}
  await record("initial");
  const links=await page.locator("a").count();
  if(links){
   // Locator.hover() scrolls a clamped-away anchor into view. A physical pointer must
   // only reach fragments already visible through the paragraph's clipping viewport.
   const point=await page.evaluate(()=>{
    const p=document.querySelector('[data-testid="description"]'),a=p.querySelector("a"),clip=p.getBoundingClientRect();
    for(const r of a.getClientRects()){
     const left=Math.max(r.left,clip.left),right=Math.min(r.right,clip.right);
     const top=Math.max(r.top,clip.top),bottom=Math.min(r.bottom,clip.bottom);
     if(right<=left||bottom<=top)continue;
     const x=(left+right)/2,y=(top+bottom)/2,hit=document.elementFromPoint(x,y);
     if(hit&&a.contains(hit))return {x,y};
    }
    return null;
   });
   if(point){await page.mouse.move(point.x,point.y);await settle(page);await record("hover");
    assert.equal((await read(page)).scroll,0,"physical hover must not reveal clamped content");}
   await page.mouse.move(740,520);
  }
  for(let i=0;i<links;i++){await page.keyboard.press("Tab");await settle(page);await record("tab"+i);
   await page.keyboard.press("Enter");await settle(page);await record("enter"+i);}
  await page.evaluate(()=>{const range=document.createRange();range.selectNodeContents(document.querySelector('[data-testid="description"]'));const s=window.getSelection();s.removeAllRanges();s.addRange(range);});
  await record("selection");reports.push({style,mode,name:spec.name,phases});await page.close();
 }
 assert.deepEqual(errors,[]);
 if(verify){
  const expected=JSON.parse(await fs.readFile(browserFixture,"utf8"));
  assert.equal(reports.length,expected.length);
  for(const [index,report] of reports.entries()){
   assert.deepEqual(report,expected[index],report.style+"/"+report.mode+"/"+report.name);
  }
 }else{
  await fs.writeFile(browserFixture,JSON.stringify(reports,null,2)+"\n");
 }
 console.log(reports.length+" actual source inline-description scenes; "+reports.reduce((n,r)=>n+r.phases.length,0)+" states");
} finally{await browser?.close();await server.close();}
