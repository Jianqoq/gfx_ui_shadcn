import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { createServer } from "vite";
import { chromium } from "playwright-core";
const root=import.meta.dirname;
const cases=JSON.parse(await fs.readFile(path.join(root,"../tests/fixtures/select-accessibility-cases.json"),"utf8"));
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});
let browser;
async function settle(page) {
  for(let i=0;i<8;i++){await page.clock.runFor(16);await page.evaluate(()=>document.body.offsetHeight);}
  await page.evaluate(()=>{for(const animation of document.getAnimations()) animation.finish();});
}
async function read(page) {
  return page.evaluate(()=>{
    const trigger=document.querySelector('[data-testid="ax-trigger"]'), list=document.querySelector('[role="listbox"]');
    const meta=JSON.parse(document.querySelector('[data-testid="ax-state"]').textContent);
    const relations=(node,attribute)=>(node?.getAttribute(attribute)??"").split(/\s+/).filter(Boolean).map(id=>{
      const target=document.getElementById(id);
      if(!target)throw new Error("Dangling "+attribute+": "+id);
      return target.getAttribute('data-testid')??target.getAttribute('role');
    });
    const labels=Array.from(trigger.labels??[],label=>label.getAttribute('data-testid'));
    const flag=attribute=>trigger.getAttribute(attribute)==='true';
    const popup=meta.open?document.querySelector('[data-testid="ax-popup"]'):null;
    const group=popup?.querySelector('[role="group"]');
    const groupLabel=group?document.getElementById(group.getAttribute('aria-labelledby')):null;
    return {open:meta.open,value:meta.value,trigger:{hasPopup:trigger.getAttribute('aria-haspopup'),expanded:flag('aria-expanded'),disabled:trigger.hasAttribute('disabled')||flag('aria-disabled'),readOnly:flag('aria-readonly'),required:flag('aria-required'),invalid:flag('aria-invalid'),controls:relations(trigger,'aria-controls'),labels,descriptions:relations(trigger,'aria-describedby'),errors:relations(trigger,'aria-errormessage')},
      list:meta.open?{multiple:list?.getAttribute('aria-multiselectable')==='true',groupName:groupLabel?.textContent,options:Array.from(list.querySelectorAll('[role="option"]'),node=>({id:node.getAttribute('data-testid'),selected:node.getAttribute('aria-selected')==='true',disabled:node.getAttribute('aria-disabled')==='true'}))}:null};
  });
}
try {
  await server.listen();
  browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
  const reports=[];
  for(const style of ['nova','vega'])for(const spec of cases){
    const page=await browser.newPage({viewport:{width:1040,height:480},deviceScaleFactor:1});const errors=[];
    page.on('pageerror',error=>errors.push(error.message));
    await page.clock.install();await page.clock.pauseAt(new Date(Date.now()+60000));
    await page.goto('http://127.0.0.1:4185/?scene=selects&accessibility='+spec.name+'&style='+style,{waitUntil:'networkidle'});
    await page.evaluate(async style=>{
      await document.fonts.ready;const c=getComputedStyle(document.querySelector('.style-'+style));document.body.classList.add('style-'+style);
      for(const property of c)if(property.startsWith('--'))document.body.style.setProperty(property,c.getPropertyValue(property));document.body.style.fontFamily=c.fontFamily;
    },style);
    const phases=[];let capturedOpen=false;
    for(const op of ['initial','open','activate','close','mode','open','escape','detach',...(spec.field?['field-update']:[])]){
      if(op==='escape') await page.keyboard.press('Escape');
      else if(op!=='initial')await page.evaluate(detail=>window.dispatchEvent(new CustomEvent('select-accessibility-change',{detail})),op);
      await settle(page);phases.push({op,state:await read(page)});
      if(op==='open'&&!capturedOpen){
        await page.screenshot({path:path.join(root,'../artifacts/browser-select-accessibility-'+style+'-'+spec.name+'-open.png')});
        capturedOpen=true;
      }
    }
    assert.deepEqual(errors,[]);
    await page.screenshot({path:path.join(root,'../artifacts/browser-select-accessibility-'+style+'-'+spec.name+'.png')});
    reports.push({style,name:spec.name,phases});await page.close();
  }
  await fs.writeFile(path.join(root,'../tests/fixtures/select-accessibility-browser.json'),JSON.stringify(reports,null,2)+'\n');
  console.log(reports.length+' official accessibility sequences, '+reports.reduce((n,r)=>n+r.phases.length,0)+' states');
} finally {await browser?.close();await server.close();}
