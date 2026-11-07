// Untouched official Input/Textarea property assignment; no clipboard or native implementation.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
import './generate.mjs';
const repo=path.resolve(import.meta.dirname,'..'),inputs=[
 'reference/text-value.html','reference/text-value.tsx','reference/capture-text-value.mjs',
 'upstream/base/input.tsx','upstream/base/textarea.tsx','reference/generated/nova/input.tsx',
 'reference/generated/nova/textarea.tsx','reference/node_modules/@base-ui/react/input/Input.mjs',
 'reference/node_modules/@base-ui/react/field/control/FieldControl.mjs',
];
const sources=Object.fromEntries(await Promise.all(inputs.map(async name=>[name,createHash('sha256').update(await fs.readFile(path.join(repo,name))).digest('hex')])));
const server=await createServer({root:import.meta.dirname,configFile:path.join(import.meta.dirname,'vite.config.mjs'),
 cacheDir:path.join(repo,'artifacts/.vite-text-value'),server:{port:4259,strictPort:true},optimizeDeps:{entries:[path.join(import.meta.dirname,'text-value.html')]}});
let browser;
async function settle(page){await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));}
async function read(page){return page.evaluate(()=>{const input=document.querySelector('[data-testid=value]');return {value:input.value,selection:[input.selectionStart,input.selectionEnd]};});}
try{
 await server.listen();
 browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage(),reports=[];
 for(const kind of ['input','textarea'])for(const state of ['editable','readonly','disabled']){
  await page.goto('http://127.0.0.1:4259/text-value.html?kind='+kind+'&state='+state);
  await page.waitForFunction(()=>typeof window.__setValue==='function');
  await settle(page);
  const phases=[{op:'initial',state:await read(page)}];
  for(const [op,value] of [['unicode','A😀B'],['same','A😀B'],['lines','one\r\nline'],['empty','']]){
   if(op==='same')await page.locator('[data-testid=value]').evaluate(node=>node.setSelectionRange(1,1));
   await page.evaluate(value=>window.__setValue(value),value);await settle(page);
   phases.push({op,input:value,state:await read(page)});
  }
  reports.push({kind,state,phases});
 }
 await fs.writeFile(path.join(repo,'tests/fixtures/text-value-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 for(const row of reports)console.log(JSON.stringify(row));
}finally{await browser?.close();await server.close();}
