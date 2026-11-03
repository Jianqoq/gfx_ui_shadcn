// Exercise real DOM mutations through the untouched installed shadcn NativeSelect.
import fs from "node:fs/promises";
import path from "node:path";
import {createHash} from "node:crypto";
import {createServer} from "vite";
import {chromium} from "playwright-core";
const root=import.meta.dirname,server=await createServer({root,configFile:path.join(root,"vite.config.mjs")});let browser;
const read=page=>page.evaluate(()=>{const s=document.querySelector('[data-testid="select"]');return {value:s.value,index:s.selectedIndex,values:Array.from(s.selectedOptions,o=>o.value),entries:Array.from(new FormData(s.form).entries()),events:JSON.parse(document.querySelector('[data-testid="events"]').textContent)}});
const load=async(name="single-default")=>{const page=await browser.newPage();await page.goto(`http://127.0.0.1:4185/?scene=native-selects&style=nova&mode=light&case=${name}`);await page.locator('select').waitFor();return page;};
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await load(),phases=[];
 const record=async op=>phases.push({op,state:await read(page)});
 await record('initial');
 const operations=[
  ['value-b',s=>{s.value='b'}],
  ['content-value-label',s=>{const b=s.options[1];b.text='Blueberry';b.value='berry';b.label='Chosen berry'}],
  ['selected-b-off',s=>{s.options[1].selected=false}],
  ['default-c-on',s=>{s.options[2].defaultSelected=true}],
  ['default-c-off',s=>{s.options[2].defaultSelected=false}],
  ['default-b-on-dirty',s=>{s.options[1].defaultSelected=true}],
  ['reset',s=>{s.form.reset()}],
  ['remove-default-b',s=>{s.options[1].defaultSelected=false}],
 ];
 for(const [op,change] of operations){await page.locator('select').evaluate(change);await record(op)}
 await page.close();
 const detached=[],before_layout=[];
 for(const connected of [false,true])for(const initial of [false,true]){
  const page=await load();
  await page.locator('select').evaluate((s,{initial,connected})=>{s.multiple=true;s.replaceChildren();const o=document.createElement('option');o.text='Detached';o.value='detached';o.defaultSelected=initial;if(connected)s.append(o);o.selected=initial;o.defaultSelected=!initial;if(!connected)s.append(o)},{initial,connected});
  (connected?before_layout:detached).push({initial,state:await read(page)});await page.close();
 }
 const unchanged=await load('controlled-frozen'),same_default=[{op:'initial',state:await read(unchanged)}];
 await unchanged.locator('select').evaluate(s=>{s.options[1].defaultSelected=false});
 same_default.push({op:'same-default',state:await read(unchanged)});await unchanged.close();
 const fallback=await load(),fallback_dirtiness=[{op:'initial',state:await read(fallback)}];
 await fallback.locator('select').evaluate(s=>{s.options[0].selected=false;s.multiple=true;s.options[0].defaultSelected=true;s.options[0].defaultSelected=false});
 fallback_dirtiness.push({op:'fallback-then-defaults',state:await read(fallback)});await fallback.close();
 const hash=async file=>createHash('sha256').update(await fs.readFile(path.join(root,file))).digest('hex');
 await fs.writeFile(path.join(root,'../tests/fixtures/native-select-dynamic-browser.json'),JSON.stringify({browser:browser.version(),source_sha256:await hash('../upstream/base/native-select.tsx'),host_sha256:await hash('native-selects.tsx'),capture_sha256:await hash('capture-native-select-dynamic.mjs'),phases,detached,before_layout,same_default,fallback_dirtiness},null,2)+'\n');
 console.log(`${phases.length} connected option states; ${detached.length} constructed states; ${before_layout.length} connected-before-layout states`);
}finally{await browser?.close();await server.close()}
