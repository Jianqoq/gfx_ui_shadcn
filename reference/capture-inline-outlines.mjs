// Outline-only captures retain the official component, metrics, clip and native UA focus style.
import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";
const root=import.meta.dirname;
const browserFixture=path.join(root,"../tests/fixtures/inline-outlines-browser.json");
const verify=process.argv.includes("--verify");
const bytes=await fs.readFile(path.join(root,"../tests/fixtures/inline-description-cases.json"));
const cases=JSON.parse(bytes).filter(c=>c.runs.some(r=>r.link));
const server=await createServer({
 root,configFile:path.join(root,"vite.config.mjs"),
 cacheDir:path.join(root,"../artifacts/.vite-inline-outlines"),
 optimizeDeps:{entries:["index.html"]},
 server:{watch:null},
});
let browser;
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const reports=[];
 for(const scale of [1,1.25,2])for(const style of ["nova","vega"])for(const mode of ["light","dark"])for(const spec of cases)for(const viewport of ["source","expanded","fractional"]){
  const page=await browser.newPage({viewport:{width:760,height:540},deviceScaleFactor:scale});await page.clock.install();
  await page.goto(`http://127.0.0.1:4185/?scene=inline-descriptions&style=${style}&mode=${mode}&case=${spec.name}`,{waitUntil:"load"});await page.locator('[data-testid="description"]').waitFor();await page.evaluate(()=>document.fonts.ready);
  await page.addStyleTag({content:'[data-testid="description"], [data-testid="description"] * {color:transparent!important;text-decoration-color:transparent!important;-webkit-text-fill-color:transparent!important}'});
  if(viewport!=="source")await page.locator('[data-testid="description"]').evaluate(p=>p.style.height="200px");
  if(viewport==="fractional")await page.locator('[data-testid="description"]').evaluate(p=>{p.style.marginLeft=".25px";p.style.marginTop=".5px"});
  // This Chrome retains the old ellipsis brush after paint-only color changes. Recreate the
  // same layout once in the oracle so glyph isolation includes its anonymous clamp marker.
  await page.locator('[data-testid="description"]').evaluate(p=>{const display=p.style.display;p.style.display="none";p.getBoundingClientRect();p.style.display=display});
  await page.mouse.move(740,520);const phases=[];
  const record=async op=>{
   await page.clock.runFor(200);
   const frame=`artifacts/browser-item-outline-${style}-${mode}-${spec.name}-${viewport}-dpr${scale}-${op}.png`;
   await page.screenshot({path:path.join(root,"..",frame)});
   phases.push({op,frame,state:await page.evaluate(()=>{
    const p=document.querySelector('[data-testid="description"]'),active=document.activeElement;
    const box=r=>({x:r.x,y:r.y,width:r.width,height:r.height});
    const s=getComputedStyle(active),main=getComputedStyle(document.querySelector('main'));
    return {scroll:p.scrollTop,box:box(p.getBoundingClientRect()),background:main.backgroundColor,focused:active.getAttribute('data-testid'),
     outline:{style:s.outlineStyle,width:s.outlineWidth,offset:s.outlineOffset,color:s.outlineColor,scheme:s.colorScheme},
     links:Array.from(p.querySelectorAll('a')).map(a=>({id:a.dataset.testid,href:a.getAttribute('href'),fragments:Array.from(a.getClientRects()).map(box)}))};
   })});
  };
  await record("initial");for(let index=0;index<await page.locator('a').count();index++){await page.keyboard.press('Tab');await record('tab'+index);}
  reports.push({name:spec.name,style,mode,scale,viewport,phases});await page.close();
 }
 const report={paint_isolation:"Transparent glyphs, text fill and decorations; original metrics, clip and UA outline retained",browser:browser.version(),case_sha256:createHash('sha256').update(bytes).digest('hex'),reports};
 if(verify){
  const pinned=JSON.parse(await fs.readFile(browserFixture,"utf8"));
  assert.equal(report.case_sha256,pinned.case_sha256);
  assert.equal(reports.length,pinned.reports.length);
  for(const [index,scene] of reports.entries()){
   assert.deepEqual(scene,pinned.reports[index],scene.style+"/"+scene.mode+"/"+scene.name+"/"+scene.viewport+"/"+scene.scale);
  }
  console.log("Verified frozen "+pinned.browser+" measurements with Chromium "+report.browser);
 }else{
  await fs.writeFile(browserFixture,JSON.stringify(report,null,2)+"\n");
 }
 await fs.writeFile(path.join(root,"../artifacts/browser-inline-outlines.json"),JSON.stringify(report,null,2)+"\n");
 console.log(`${reports.length} actual browser outline scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
 console.log(JSON.stringify(reports.filter(r=>r.scale===1&&r.style==='nova'&&r.name==='wrapped-link'&&r.viewport==='expanded').map(r=>({mode:r.mode,outline:r.phases[1].state.outline}))));
}finally{await browser?.close();await server.close()}
