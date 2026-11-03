import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname,repo=path.resolve(root,".."),cases=JSON.parse(await fs.readFile(path.join(repo,"tests/fixtures/input-group-cases.json"),"utf8"));
const server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
async function settle(page){await page.evaluate(async()=>{await Promise.all(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});}
async function read(page){return page.evaluate(()=>{
 const group=document.querySelector('[data-testid="group"]'),box=element=>{const r=element.getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height};};
 const css=element=>{const c=getComputedStyle(element);return Object.fromEntries(['display','flexDirection','order','paddingTop','paddingRight','paddingBottom','paddingLeft','marginLeft','marginRight','height','minHeight','fontSize','fontWeight','lineHeight','color','backgroundColor','borderTopWidth','borderTopColor','borderTopLeftRadius','boxShadow','opacity','resize'].map(k=>[k,c[k]]));};
 return {focused:document.activeElement?.getAttribute('data-testid')??null,focusVisible:group.matches(':has([data-slot=input-group-control]:focus-visible)'),counts:JSON.parse(document.querySelector('[data-testid="counts"]').textContent),group:{box:box(group),css:css(group),role:group.getAttribute('role')},parts:[...group.querySelectorAll('[data-testid]')].map(element=>({id:element.getAttribute('data-testid'),tag:element.tagName.toLowerCase(),slot:element.getAttribute('data-slot'),box:box(element),css:css(element),value:element.value??null,disabled:element.disabled??null,readOnly:element.readOnly??null,invalid:element.getAttribute('aria-invalid')}))};
});}
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:760,height:540}});
  await page.goto(`http://127.0.0.1:4185/?scene=input-groups&style=${style}&mode=${mode}&case=${spec.name}`,{waitUntil:'load'});
  await page.getByTestId('group').waitFor();await page.evaluate(()=>document.fonts.ready);
  const phases=[];
  const record=async op=>{await settle(page);const frame=`artifacts/browser-input-group-${style}-${mode}-${spec.name}-${phases.length}.png`;await page.screenshot({path:path.join(repo,frame)});phases.push({op,state:await read(page),frame});};
  await record('initial');
  const addon=spec.children.find(part=>part.type==='addon');
  if(addon){const target=page.getByTestId(addon.id);const r=await target.boundingBox();await target.click({position:{x:addon.align==='inline-end'?r.width-1:1,y:r.height/2}});await record('addon');}
  await page.getByTestId('outside').click();await record('outside');
  const action=spec.children.find(part=>part.button);
  if(action&&!action.disabled){await page.getByTestId(action.nested?'button-label':'action').click();await record('button');await page.getByTestId('outside').click();}
  await page.keyboard.press('Shift+Tab');await record('shift-tab');
  reports.push({style,mode,spec,phases});await page.close();
  if(reports.length%24===0)console.log(`${reports.length} browser input groups captured`);
 }
 const hash=async name=>createHash('sha256').update(await fs.readFile(path.join(repo,name))).digest('hex');
 const sources=['tests/fixtures/input-group-cases.json','upstream/base/input-group.tsx','upstream/base/input.tsx','upstream/base/textarea.tsx','upstream/base/button.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/input-groups.tsx','reference/capture-input-groups.mjs','reference/generate.mjs','reference/registry-base.mjs','upstream/build/base-registry.ts'];
 const result={browser:await browser.version(),sources:Object.fromEntries(await Promise.all(sources.map(async name=>[name,await hash(name)]))),reports};
 await fs.writeFile(path.join(repo,'tests/fixtures/input-group-browser.json'),JSON.stringify(result,null,2)+'\n');
 console.log(`${reports.length} official input group scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
} finally {await browser?.close();await server.close();}
