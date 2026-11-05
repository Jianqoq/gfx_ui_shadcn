import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4209,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));});}
async function read(page){return page.evaluate(()=>{
 const box=element=>{if(!element)return null;const b=element.getBoundingClientRect();return{x:b.x,y:b.y,width:b.width,height:b.height};};
 const part=element=>element?{id:element.id,box:box(element),role:element.getAttribute('role'),controlTargets:(element.getAttribute('aria-controls')??'').split(/\s+/).filter(Boolean).map(id=>{const target=document.getElementById(id);return{id,slot:target?.getAttribute('data-slot')??null,name:target?.getAttribute('data-testid')??null,role:target?.getAttribute('role')??null};}),tabIndex:element.tabIndex,disabled:element.disabled??false,expanded:element.getAttribute('aria-expanded'),hasPopup:element.getAttribute('aria-haspopup'),controls:element.getAttribute('aria-controls'),text:element.textContent,value:element.value??null}:null;
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),focused:document.activeElement?.getAttribute('data-testid')??null,
  trigger:part(document.querySelector('[data-testid=trigger]')),input:part(document.querySelector('[data-testid=input]')),popup:part(document.querySelector('[data-testid=content]')),
  options:[...document.querySelectorAll('[role=option]')].map(element=>({name:element.getAttribute('data-testid'),box:box(element),selected:element.getAttribute('aria-selected'),disabled:element.getAttribute('aria-disabled'),highlighted:element.hasAttribute('data-highlighted')}))};
 });}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const kind of ['embedded','popup']){
  const page=await browser.newPage({viewport:{width:900,height:650}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4209/combobox-trigger.html?style=${style}&mode=${mode}&kind=${kind}`);await page.getByTestId('trigger').waitFor();
  const phases=[],record=async op=>{
   await settle(page);const phase={op,state:await read(page)};
   if(['keyboard-open','search-trimmed'].includes(op)){
    const frame=`artifacts/browser-combobox-trigger-${style}-${mode}-${kind}-${op}.png`;
    await page.screenshot({path:path.join(repo,frame)});
    phase.frame=frame;phase.frameSha256=createHash('sha256').update(await fs.readFile(path.join(repo,frame))).digest('hex');
   }
   phases.push(phase);
  };
  const command=async name=>{await page.evaluate(name=>window.triggerCommand(name),name);await settle(page);};
  await record('initial');await page.getByTestId('trigger').focus();await record('focus-trigger');
  await page.keyboard.press('ArrowDown');await record('keyboard-open');
  await page.getByTestId('input').fill('bl');await record('filter');await page.keyboard.press('ArrowDown');await record('highlight-filtered');await page.keyboard.press('Enter');await record('select-blueberry');
  await page.getByTestId('trigger').focus();await page.keyboard.press('ArrowUp');await record('keyboard-reopen');await page.getByTestId('input').fill('Blueberry');await record('search-selected');await page.getByTestId('input').fill(' \uFEFFBlueberry \uFEFF');await record('search-trimmed');await page.keyboard.press('Escape');await record('escape');
  await command('reset');await page.getByTestId('trigger').click();await record('pointer-open');if(kind==='popup'){await page.getByTestId('trigger').click();await record('pointer-close');await page.getByTestId('trigger').click();await record('pointer-reopen');}await command('resize');await record('resize-open');await page.getByTestId('outside').click();await record('outside');
  await command('reset');await command('own-disabled');await record('own-disabled');
  await command('reset');await command('readonly');await page.getByTestId('trigger').click();await record('readonly-click');
  await command('reset');await command('disabled');await record('disabled');
  if(kind==='embedded'){
   await page.getByTestId('input').focus();await page.keyboard.insertText('Ap');await record('disabled-type');
   await command('reset');await page.getByTestId('input').fill('bl');await page.keyboard.press('ArrowDown');await page.keyboard.press('Enter');
   await command('disabled');await page.getByTestId('input').fill('');await record('disabled-clear');
  }
  await command('reset');await page.getByTestId('trigger').focus();await page.keyboard.press('ArrowDown');await record('tab-open');
  await page.keyboard.press('Tab');await record('tab-out');
  await command('reset');await page.getByTestId('trigger').focus();await page.keyboard.press('b');await record('typeahead-disabled-label');await page.keyboard.press('b');await record('typeahead-cycle');await page.keyboard.press('ArrowDown');await page.keyboard.press('Escape');await page.getByTestId('trigger').focus();await page.keyboard.press('a');await record('typeahead-after-reopen');
  const state=op=>phases.find(phase=>phase.op===op).state;
  const expect=(condition,message)=>{if(!condition)throw Error(`${style}/${mode}/${kind}: ${message}`);};
  expect(state('keyboard-open').open&&state('keyboard-open').focused==='input','ArrowDown must open and focus the editor');
  expect(state('select-blueberry').value==='Blueberry'&&!state('select-blueberry').open,'Enter must commit and close a single selection');
  expect(!state('escape').open&&!state('outside').open,'Escape and outside press must dismiss');
  expect(state('own-disabled').trigger.disabled,'local Trigger disability must reach the native button');
  expect(!state('readonly-click').open,'read-only Trigger must not open');
  expect(state('disabled').trigger.disabled,'Root disability must reach the Trigger');
  expect(state('search-selected').options.length===(kind==='popup'?1:3),'an unchanged selection label may bypass, while a typed popup search must filter');
  expect(state('typeahead-disabled-label').value==='Banana'&&!state('typeahead-disabled-label').open,'Source closed typeahead matches supplied labels independently of option disability');
  expect(state('typeahead-cycle').value==='Blueberry'&&!state('typeahead-cycle').open,'Source repeated-key session must cycle labels');
  expect(state('search-trimmed').options.length===1,'Source search trims ECMAScript whitespace including BOM');
  expect(state('typeahead-after-reopen').value==='Apple','opening the popup must reset the closed typeahead string');
  expect(!state('tab-out').open&&state('tab-out').focused==='outside'&&state('tab-out').events.at(-1)?.[2]==='focus-out','Tab must close with focus-out and preserve the outside focus');
  if(kind==='embedded'){
   expect(!state('disabled').input.disabled,'styled render must retain its explicit native disabled=false');
   expect(state('disabled-type').query==='Ap'&&!state('disabled-type').open,'disabled Root must still accept an enabled rendered editor query without opening');
   expect(state('disabled-clear').value===null&&state('disabled-clear').query===''&&!state('disabled-clear').open,'enabled rendered editor must retain Source clearing callbacks');
  }
  if(errors.length)throw Error(errors.join('; '));
  const frame=`artifacts/browser-combobox-trigger-${style}-${mode}-${kind}.png`;await page.screenshot({path:path.join(repo,frame)});
  reports.push({style,mode,kind,phases,frame,frameSha256:createHash('sha256').update(await fs.readFile(path.join(repo,frame))).digest('hex')});await page.close();console.log(`${style}/${mode}/${kind}: ${phases.length} trigger states`);
 }
 const names=['reference/combobox-trigger.html','reference/combobox-trigger.tsx','reference/capture-combobox-trigger.mjs','reference/document-theme.ts','upstream/base/combobox.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/generate.mjs','reference/generated/reference.css','reference/package-lock.json','reference/vite.config.mjs','assets/Inter.ttf',
 ...['trigger/ComboboxTrigger.mjs','input/ComboboxInput.mjs','root/ComboboxRoot.mjs','root/AriaCombobox.mjs','positioner/ComboboxPositioner.mjs','store.mjs'].map(name=>'reference/node_modules/@base-ui/react/combobox/'+name)];
 const sources=Object.fromEntries(await Promise.all(names.map(async name=>[name,createHash('sha256').update(await fs.readFile(path.join(repo,name))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/combobox-trigger-browser.json'),JSON.stringify({browser:await browser.version(),scope:'controlled standalone Trigger with external or popup input; Source evidence only',sources,reports},null,2)+'\n');
}finally{await browser?.close();await server.close();}
