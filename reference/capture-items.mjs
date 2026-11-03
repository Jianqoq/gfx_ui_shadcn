import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname;
const cases=JSON.parse(await fs.readFile(path.join(root,"../tests/fixtures/item-cases.json"),"utf8"));
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});
let browser;
async function settle(page) {
  await page.clock.runFor(200);
  await page.evaluate(()=>{for(const a of document.getAnimations()) a.finish();});
}
async function read(page) {
  return page.evaluate(()=>({
    count:Number(document.querySelector('[data-testid="activation-count"]').textContent),
    rows:Array.from(document.querySelectorAll('[data-testid]:not(output)')).map(node=>{
      const r=node.getBoundingClientRect(),s=getComputedStyle(node);
      return {id:node.dataset.testid,box:{x:r.x,y:r.y,width:r.width,height:r.height},
        font:s.fontSize,line:s.lineHeight,weight:s.fontWeight,gap:s.gap,
        padding:[s.paddingTop,s.paddingRight,s.paddingBottom,s.paddingLeft],
        color:s.color,background:s.backgroundColor,border:s.borderColor,radius:s.borderRadius,
        display:s.display,overflow:s.overflow,clamp:s.webkitLineClamp,flex:s.flex,
        transform:s.transform,role:node.getAttribute("role"),tag:node.tagName,
        focus:node===document.activeElement};
    })
  }));
}
try {
  await server.listen();
  browser=await chromium.launch({
    executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless:true
  });
  const reports=[],errors=[];
  for(const style of ["nova","vega"]) for(const mode of ["light","dark"]) for(const spec of cases) {
    const page=await browser.newPage({viewport:{width:760,height:540},deviceScaleFactor:1});
    page.on("pageerror",e=>errors.push(e.message));
    await page.clock.install();await page.clock.pauseAt(new Date(Date.now()+60000));
    await page.goto("http://127.0.0.1:4185/?scene=items&style="+style+"&mode="+mode+"&case="+spec.name,{waitUntil:"networkidle"});
    await page.evaluate(()=>document.fonts.ready);await settle(page);
    const phases=[];
    const prefix="browser-items-"+style+"-"+mode+"-"+spec.name;
    async function record(op) {
      const state=await read(page);
      let frame;
      if(state.rows.some(row=>row.id==="media-image")) {
        frame="artifacts/"+prefix+"-phase"+phases.length+".png";
        await page.screenshot({path:path.join(root,"..",frame)});
      }
      phases.push({op,state,...(frame?{frame}:{})});
    }
    await record("initial");
    if(spec.actions!==false&&!spec.standalone) {
      await page.getByTestId("action").click();await settle(page);await record("action");
    }
    if(spec.dynamic||spec.dynamicMedia) {
      const ops=spec.dynamic?["size","description","size","description"]:["media","media"];
      for(const op of ops) {
        await page.evaluate(detail=>window.dispatchEvent(new CustomEvent("item-change",{detail})),op);
        await settle(page);await record(op);
      }
    }
    if(spec.element) {
      await page.getByTestId("item").hover();await settle(page);await record("hover");
      if(spec.element==="link") for(const [key,op] of [["Tab","tab"],["Space","space"],["Enter","enter"]]) {
        await page.keyboard.press(key);await settle(page);await record(op);
      }
    }
    await page.screenshot({path:path.join(root,"../artifacts/"+prefix+".png")});
    reports.push({style,mode,name:spec.name,phases});await page.close();
  }
  assert.deepEqual(errors,[]);
  await fs.writeFile(path.join(root,"../tests/fixtures/items-browser.json"),JSON.stringify(reports,null,2)+"\n");
  console.log(reports.length+" official Item cases; "+reports.reduce((n,c)=>n+c.phases.length,0)+" states");
} finally {await browser?.close();await server.close();}
