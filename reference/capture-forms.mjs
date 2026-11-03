import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname,server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
async function settle(page){for(let i=0;i<8;i++){await page.clock.runFor(16);await page.evaluate(()=>document.body.offsetHeight);}await page.evaluate(()=>{for(const animation of document.getAnimations())animation.finish();});}
async function read(page){return page.evaluate(()=>{
 const form=document.querySelector("form");
 return {entries:Array.from(new FormData(form)),valid:form.checkValidity(),meta:JSON.parse(document.querySelector('[data-testid="mixed-state"]').textContent),
 bounds:Object.fromEntries(["mixed-note","mixed-fruit","mixed-cash","mixed-margin","mixed-submit","mixed-reset"].map(id=>{const rect=form.querySelector(`[data-testid="${id}"]`).getBoundingClientRect();return [id,{x:rect.x,y:rect.y,width:rect.width,height:rect.height}];})),
 focus:document.activeElement?.getAttribute("data-testid")??document.activeElement?.getAttribute("type"),
 options:{noValidate:form.noValidate,disabled:form.querySelector('[data-testid="mixed-submit"]').disabled,submitType:form.querySelector('[data-testid="mixed-submit"]').type},
 checked:Array.from(form.querySelectorAll('input[type="radio"]'),n=>({value:n.value,checked:n.checked,default:n.defaultChecked,missing:n.validity.valueMissing,readonly:n.readOnly})),
 };
});}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});
 const reports=[];
 for(const style of ["nova","vega"])for(const variant of ["basic","cancel-reset","no-validate","disabled-default","no-default"]){
  const page=await browser.newPage({viewport:{width:760,height:640}});await page.clock.install();await page.clock.pauseAt(new Date(Date.now()+60000));
  await page.goto("http://127.0.0.1:4185/?scene=selects&mixed-form=1&style="+style+"&form-variant="+variant,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);await settle(page);
  const initial=await read(page);
  if(initial.options.noValidate!==(variant==="no-validate")||initial.options.disabled!==(variant==="disabled-default")||initial.options.submitType!==(variant==="no-default"?"button":"submit"))throw new Error("Wrong form variant "+variant);
  const phases=[{op:"initial",state:initial}];
  await page.screenshot({path:path.join(root,`../artifacts/browser-forms-${style}-${variant}-0.png`)});
  for(const op of ["submit","note","enter","fruit","submit","values","submit","reset"]){
   if(op==="note")await page.getByTestId("mixed-note").fill("edited");
   else if(op==="enter")await page.keyboard.press("Enter");
   else await page.evaluate(detail=>window.dispatchEvent(new CustomEvent("mixed-form-change",{detail})),op);
   await settle(page);phases.push({op,state:await read(page)});
   if(phases.length===8)await page.screenshot({path:path.join(root,`../artifacts/browser-forms-${style}-${variant}-7.png`)});
  }
  reports.push({style,variant,phases});await page.close();
 }
 await fs.writeFile(path.join(root,"../tests/fixtures/forms-browser.json"),JSON.stringify(reports,null,2)+"\n");
 console.log(reports.length+" mixed form sequences; "+reports.reduce((n,r)=>n+r.phases.length,0)+" real HTML states");
}finally{await browser?.close();await server.close();}
