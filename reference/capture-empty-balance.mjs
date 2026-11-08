import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";
const root=import.meta.dirname,artifacts=path.join(root,"../artifacts");
await fs.mkdir(artifacts,{recursive:true});
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs"),
 cacheDir:path.join(artifacts,"empty-balance-vite"),optimizeDeps:{entries:["empty-balance.html"]},
 server:{port:4197,strictPort:true}});
let browser;
const all=[];
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const page=await browser.newPage({viewport:{width:600,height:460},deviceScaleFactor:1}),errors=[];
 page.on("pageerror",e=>errors.push(e.message));
 for(const style of ["nova","vega"])for(const mode of ["light","dark"]) {
  await page.goto("http://127.0.0.1:4197/empty-balance.html?style="+style+"&mode="+mode,{waitUntil:"networkidle"});
  await page.evaluate(()=>Promise.all([document.fonts.load("400 14px Inter"),document.fonts.load("500 18px Inter")]));
  await page.waitForFunction(()=>typeof window.emptyBalancePhase==="function");
  const phases=[];
  for(const phase of ["balanced","auto","restored"]) {
   await page.evaluate(phase=>window.emptyBalancePhase(phase),phase);
   await page.waitForFunction(phase=>document.querySelector("main").dataset.phase===phase,phase);
   await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
   const rows=await page.locator("[data-testid]").evaluateAll(nodes=>nodes.map(node=>{
    const b=node.getBoundingClientRect(),lines=[];
    if(node.childNodes.length===1&&node.firstChild.nodeType===Node.TEXT_NODE) {
     const text=node.firstChild,range=document.createRange();
     for(let i=0;i<text.length;i++) {
      range.setStart(text,i);range.setEnd(text,i+1);
      const rect=range.getBoundingClientRect();
      let line=lines.find(line=>line.y===rect.y);
      if(!line){line={y:rect.y,text:""};lines.push(line);}
      line.text+=text.textContent[i];
     }
    }
    return{id:node.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},lines:lines.map(line=>line.text.trim())};
   }));
   const message=rows.find(row=>row.id==="message");
   assert.deepEqual(message.lines,phase==="auto"?["No tasks to show right now. Add a task","to get started."]:["No tasks to show right now.","Add a task to get started."]);
   await page.screenshot({path:path.join(artifacts,"browser-empty-balance-"+style+"-"+mode+"-"+phase+".png")});
   phases.push({phase,rows});
  }
  all.push({style,mode,browser:browser.version(),phases});
 }
 assert.deepEqual(errors,[]);
 await fs.writeFile(path.join(artifacts,"browser-empty-balance.json"),JSON.stringify(all,null,2)+"\n");
 console.log(JSON.stringify({profiles:all.length,phases:12,browser:browser.version()}));
}finally{await browser?.close();await server.close();}
