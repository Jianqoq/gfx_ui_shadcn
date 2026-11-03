// Actual focus ownership, affordance and reveal are separate browser observations.
import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname;
const bytes=await fs.readFile(path.join(root,"../tests/fixtures/inline-description-cases.json"));
const cases=JSON.parse(bytes).filter(c=>c.runs.some(r=>r.link));
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const reports=[],unavailable=[];
 for(const style of ["nova","vega"])for(const mode of ["light","dark"])for(const spec of cases)for(let index=0;index<spec.runs.filter(r=>r.link).length;index++)for(const action of ["programmatic-hidden","programmatic-visible","keyboard","pointer"]){
  const page=await browser.newPage({viewport:{width:760,height:540},deviceScaleFactor:1});await page.clock.install();
  await page.goto(`http://127.0.0.1:4185/?scene=inline-descriptions&style=${style}&mode=${mode}&case=${spec.name}`,{waitUntil:"load"});
  const description=page.locator('[data-testid="description"]');await description.waitFor();await page.evaluate(()=>document.fonts.ready);
  await page.addStyleTag({content:'[data-testid="description"], [data-testid="description"] * {color:transparent!important;text-decoration-color:transparent!important;-webkit-text-fill-color:transparent!important}'});
  // Clear this Chrome's retained anonymous ellipsis brush after the paint-only isolation.
  await description.evaluate(p=>{const d=p.style.display;p.style.display="none";p.getBoundingClientRect();p.style.display=d});
  await page.mouse.move(740,520);const target=page.locator('a').nth(index);
  let pointer=null;
  if(action==="pointer"){
   pointer=await target.evaluate(a=>{
    const p=a.closest('[data-testid="description"]').getBoundingClientRect();
    for(const r of a.getClientRects()){
     const x0=Math.max(p.left,r.left),y0=Math.max(p.top,r.top),x1=Math.min(p.right,r.right),y1=Math.min(p.bottom,r.bottom);
     if(x1>x0&&y1>y0){const x=(x0+x1)/2,y=(y0+y1)/2;if(document.elementFromPoint(x,y)?.closest('a')===a)return {x,y};}
    }return null;
   });
   if(!pointer){unavailable.push({name:spec.name,style,mode,index,reason:"no initially visible hit fragment"});await page.close();continue;}
  }
  const phases=[];
  const record=async op=>{
   await page.clock.runFor(200);
   const frame=`artifacts/browser-inline-modality-${style}-${mode}-${spec.name}-${action}-${index}-${op}.png`;
   await page.screenshot({path:path.join(root,"..",frame)});
   phases.push({op,frame,state:await page.evaluate(()=>{
    const p=document.querySelector('[data-testid="description"]'),active=document.activeElement;
    const box=r=>({x:r.x,y:r.y,width:r.width,height:r.height});
    return {scroll:p.scrollTop,box:box(p.getBoundingClientRect()),focused:active?.getAttribute('data-testid'),focus_visible:active?.matches(':focus-visible')??false,
     links:Array.from(p.querySelectorAll('a')).map(a=>({id:a.dataset.testid,href:a.getAttribute('href'),box:box(a.getBoundingClientRect()),fragments:Array.from(a.getClientRects()).map(box)}))};
   })});
  };
  await record("initial");
  if(action==="pointer"){await page.mouse.click(pointer.x,pointer.y);await page.mouse.move(740,520);}
  else if(action==="keyboard"){for(let n=0;n<=index;n++)await page.keyboard.press('Tab');}
  else await target.evaluate((a,visible)=>a.focus({focusVisible:visible}),action==="programmatic-visible");
  await record("focused");
  const final=phases.at(-1).state,visible=action==="keyboard"||action==="programmatic-visible";
  if(final.focused!==`link-${index}`||final.focus_visible!==visible)throw new Error(JSON.stringify({name:spec.name,action,index,final}));
  reports.push({name:spec.name,style,mode,index,action,pointer,phases});await page.close();
 }
 await fs.writeFile(path.join(root,"../tests/fixtures/inline-modality-browser.json"),JSON.stringify({browser:browser.version(),scale:1,case_sha256:createHash('sha256').update(bytes).digest('hex'),reports,unavailable},null,2)+"\n");
 console.log(`${reports.length} actual browser modality scenes / ${reports.length*2} states; ${unavailable.length} hidden targets excluded from physical pointer actions`);
}finally{await browser?.close();await server.close()}
