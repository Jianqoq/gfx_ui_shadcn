// Browser undo grouping is a semantic oracle, not a component implementation.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate.mjs';
const repo=path.resolve(import.meta.dirname,'..');
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/input-history-cases.json'),'utf8'));
const inputs=['reference/capture-input-history.mjs','reference/password.html','reference/password.tsx',
 'tests/fixtures/password-cases.json','tests/fixtures/input-history-cases.json','upstream/base/input.tsx',
 'reference/node_modules/@base-ui/react/input/Input.mjs','reference/node_modules/@base-ui/react/field/control/FieldControl.mjs'];
const sources=Object.fromEntries(await Promise.all(inputs.map(async name=>[name,createHash('sha256').update(await fs.readFile(path.join(repo,name))).digest('hex')])));
const server=await createServer({root:import.meta.dirname,configFile:path.join(import.meta.dirname,'vite.config.mjs'),
 cacheDir:path.join(repo,'artifacts/.vite-input-history'),server:{port:4258,strictPort:true},optimizeDeps:{entries:[path.join(import.meta.dirname,'password.html')]}});
let browser;
try{
 await server.listen();
 browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:600,height:240},locale:'en-US'}),reports=[];
 for(const hidden of [true,false])for(const spec of cases){
  await page.goto('http://127.0.0.1:4258/password.html?style=nova&mode=light&case='+spec.source);
  await page.waitForFunction(()=>typeof window.__passwordAction==='function');
  await page.evaluate(async hidden=>{
   if(!hidden)window.__passwordAction('toggle');
   await document.fonts.ready;
   const input=document.querySelector('[data-testid=password]');input.focus();input.setSelectionRange(0,0);
  },hidden);
  const phases=[];
  for(const op of spec.ops){
   if(op.startsWith('type:'))await page.keyboard.type(op.slice(5));
   else await page.keyboard.press(op);
   phases.push({op,...await page.evaluate(()=>{
    const input=document.querySelector('[data-testid=password]');
    return {value:input.value,selection:[input.selectionStart,input.selectionEnd],events:window.__passwordState().events};
   })});
  }
  reports.push({hidden,name:spec.name,source:spec.source,phases});
 }
 await fs.writeFile(path.join(repo,'tests/fixtures/input-history-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(reports.length+' official Input history sequences');
 for(const row of reports.filter(row=>row.hidden))console.log(JSON.stringify(row));
}finally{await browser?.close();await server.close();}
