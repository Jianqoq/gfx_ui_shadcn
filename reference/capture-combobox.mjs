import {readPortalTheme} from './portal-theme.mjs';
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4199,strictPort:true},optimizeDeps:{include:['@base-ui/react']}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));});}
async function read(page){const portalTheme=await readPortalTheme(page);const value=await page.evaluate(()=>{
 const input=document.querySelector('[data-testid=input]'),active=input.getAttribute('aria-activedescendant'),popup=document.querySelector('[data-testid=content]');
 const box=e=>{const b=e.getBoundingClientRect();return{x:b.x,y:b.y,width:b.width,height:b.height};};
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),input:input.value,role:input.getAttribute('role'),expanded:input.getAttribute('aria-expanded'),active:active?document.getElementById(active)?.getAttribute('data-testid')??null:null,focused:document.activeElement?.getAttribute('data-testid')??null,popup:popup?box(popup):null,
 options:[...document.querySelectorAll('[role=option]')].map(e=>({name:e.getAttribute('data-testid'),text:e.textContent,selected:e.getAttribute('aria-selected'),disabled:e.getAttribute('aria-disabled'),highlighted:e.hasAttribute('data-highlighted'),box:box(e)})),empty:document.querySelector('[data-testid=empty]')?.getBoundingClientRect().height??0};
});return {...value,portalTheme};}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const name of ['single','selected','multiple']){
  const page=await browser.newPage({viewport:{width:900,height:650}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4199/combobox.html?style=${style}&mode=${mode}&case=${name}`);await page.getByTestId('input').waitFor();await settle(page);
  const phases=[],record=async op=>{await settle(page);phases.push({op,state:await read(page)});};
  await record('initial');await page.getByTestId('input').click();await record('click');
  for(const key of ['ArrowDown','ArrowDown','ArrowUp','Home','Escape']){await page.keyboard.press(key);await record(key);}
  await page.getByTestId('input').fill('bl');await record('filter-bl');await page.keyboard.press('ArrowDown');await record('filtered-down');await page.keyboard.press('Enter');await record('select-blueberry');
  if(name==='multiple'){await page.getByTestId('input').fill('');await page.keyboard.press('Backspace');await record('remove-last');}
  else{const clear=page.locator('[data-slot=combobox-clear]');if(await clear.count())await clear.click();await record('clear');}
  await page.getByTestId('input').fill('zzz');await record('empty');await page.keyboard.press('Enter');await record('submit-no-highlight');await page.keyboard.press('Escape');await record('escape-empty');await page.getByTestId('outside').click();await record('outside');
  await page.getByTestId('disable').click();await record('disabled');await page.getByTestId('disable').click();await page.getByTestId('readonly').click();await record('readonly');
  await page.mouse.move(880,630);const frame=`artifacts/browser-combobox-${style}-${mode}-${name}.png`;await page.screenshot({path:path.join(repo,frame)});
  if(errors.length)throw Error(errors.join('; '));reports.push({style,mode,name,phases,frame,frameSha256:createHash('sha256').update(await fs.readFile(path.join(repo,frame))).digest('hex')});await page.close();console.log(`${style}/${mode}/${name}: ${phases.length} states`);
 }
 const page=await browser.newPage();await page.goto('http://127.0.0.1:4199/combobox.html');const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/combobox-filter-cases.json'),'utf8'));
 const filtering=await page.evaluate(cases=>window.readComboboxFilters(cases),cases);await page.close();
 const paths=['reference/document-theme.ts','reference/portal-theme.mjs','upstream/base/combobox.tsx','upstream/base/input-group.tsx','upstream/base/button.tsx','upstream/styles/nova.css','upstream/styles/vega.css','upstream/themes.ts','reference/generate.mjs','reference/combobox.html','reference/combobox.tsx','reference/capture-combobox.mjs','reference/icons.tsx','reference/cn.ts','reference/package-lock.json','reference/vite.config.mjs','reference/generated/reference.css','tests/fixtures/combobox-filter-cases.json','assets/Inter.ttf',
 ...['root/ComboboxRoot.mjs','root/AriaCombobox.mjs','input/ComboboxInput.mjs','item/ComboboxItem.mjs','root/utils/index.mjs','root/utils/useFilter.mjs','chip/ComboboxChip.mjs','chip-remove/ComboboxChipRemove.mjs','clear/ComboboxClear.mjs','store.mjs'].map(p=>'reference/node_modules/@base-ui/react/combobox/'+p),'reference/node_modules/@base-ui/react/internals/filter.mjs','reference/node_modules/@base-ui/react/internals/useAnchorPositioning.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async f=>[f,createHash('sha256').update(await fs.readFile(path.join(repo,f))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/combobox-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports,filtering},null,2)+'\n');console.log(`${reports.length} official scenes; ${filtering.length} locale filters`);
}finally{await browser?.close();await server.close();}
