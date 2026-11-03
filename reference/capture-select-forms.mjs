import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname,cases=JSON.parse(await fs.readFile(path.join(root,"../tests/fixtures/select-form-cases.json"),"utf8"));
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
async function settle(page){for(let i=0;i<8;i++){await page.clock.runFor(16);await page.evaluate(()=>document.body.offsetHeight);}await page.evaluate(()=>{for(const animation of document.getAnimations())animation.finish();});}
async function read(page){
 return page.evaluate(()=>{
  const form=document.querySelector("form"),input=form.querySelector('input[aria-hidden="true"]'),trigger=form.querySelector('[data-testid="form-trigger"]');
  return {value:JSON.parse(document.querySelector('[data-testid="form-state"]').textContent),
   snapshot:{entries:Array.from(new FormData(form)),will_validate:input.willValidate,value_missing:input.validity.valueMissing,valid:input.validity.valid},
   placeholder:trigger.hasAttribute("data-placeholder"),display:trigger.querySelector('[data-slot="select-value"]').textContent};
 });
}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const reports=[];
 for(const style of ["nova","vega"])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:760,height:360}}),errors=[];
  page.on("pageerror",error=>errors.push(error.message));await page.clock.install();await page.clock.pauseAt(new Date(Date.now()+60000));
  await page.goto("http://127.0.0.1:4185/?scene=selects&form="+spec.name+"&style="+style,{waitUntil:"networkidle"});
  await page.evaluate(()=>document.fonts.ready);await settle(page);
  const phases=[{op:"initial",state:await read(page)}];
  for(const op of ["change","reset"]){
   await page.evaluate(detail=>window.dispatchEvent(new CustomEvent("select-form-change",{detail})),op);await settle(page);
   phases.push({op,state:await read(page)});
  }
  assert.deepEqual(phases[2].state,phases[1].state,"the pinned Root has no form-reset value handler");
  assert.deepEqual(errors,[]);reports.push({style,name:spec.name,phases});await page.close();
 }
 await fs.writeFile(path.join(root,"../tests/fixtures/select-forms-browser.json"),JSON.stringify(reports,null,2)+"\n");
 console.log(reports.length+" official form projections, "+reports.reduce((n,r)=>n+r.phases.length,0)+" states; reset behavior captured");
}finally{await browser?.close();await server.close();}
