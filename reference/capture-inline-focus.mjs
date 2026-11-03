// Actual pinned ItemDescription focus scrolling at independent device scales.
import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname;
const source=await fs.readFile(path.join(root,"../tests/fixtures/inline-description-cases.json"));
const cases=JSON.parse(source);
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const reports=[];
 for(const scale of [1,1.25,2])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:760,height:540},deviceScaleFactor:scale});
  await page.clock.install();
  await page.goto("http://127.0.0.1:4185/?scene=inline-descriptions&style=nova&mode=light&case="+spec.name,{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);
  const phases=[];
  const read=()=>page.evaluate(()=>{
   const p=document.querySelector('[data-testid="description"]');
   const box=r=>({x:r.x,y:r.y,width:r.width,height:r.height});
   return {scroll:p.scrollTop,scrollHeight:p.scrollHeight,clientHeight:p.clientHeight,box:box(p.getBoundingClientRect()),
    active:document.activeElement?.getAttribute("data-testid"),
    links:Array.from(p.querySelectorAll("a")).map(a=>({id:a.dataset.testid,href:a.getAttribute("href"),box:box(a.getBoundingClientRect()),fragments:Array.from(a.getClientRects()).map(box)}))};
  });
  phases.push({op:"initial",state:await read()});
  const count=await page.locator("a").count();
  for(let index=0;index<count;index++){
   await page.keyboard.press("Tab");await page.clock.runFor(200);
   phases.push({op:"tab"+index,state:await read()});
  }
  reports.push({name:spec.name,scale,phases});await page.close();
 }
 await fs.writeFile(path.join(root,"../tests/fixtures/inline-focus-browser.json"),JSON.stringify({browser:browser.version(),case_sha256:createHash("sha256").update(source).digest("hex"),reports},null,2)+"\n");
 console.log(reports.length+" browser focus scenes / "+reports.reduce((n,r)=>n+r.phases.length,0)+" states");
 console.log(JSON.stringify(reports.filter(r=>r.phases.length>1).map(r=>({name:r.name,scale:r.scale,scrolls:r.phases.map(p=>p.state.scroll)}))));
}finally{await browser?.close();await server.close()}
