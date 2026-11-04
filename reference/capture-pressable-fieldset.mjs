// Independent official native buttons: ARIA disability does not imply HTML :disabled.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4199,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));await new Promise(r=>requestAnimationFrame(r));});}
async function read(page){return page.evaluate(()=>{
 const controls=[...document.querySelectorAll('button[data-testid]')].map(button=>{
  button.focus();const focusable=document.activeElement===button;button.blur();
  return {name:button.dataset.testid,disabled:button.disabled,effectiveDisabled:button.matches(':disabled'),
   ariaDisabled:button.getAttribute('aria-disabled')==='true',focusable,opacity:Number(getComputedStyle(button).opacity)};
 });
 return {state:JSON.parse(document.querySelector('[data-testid=state]').textContent),controls};
});}
const operations=[['initial',{}],['inner-disabled',{inner:true}],['own-disabled',{own:true}],['inner-enabled',{inner:false}],
 ['own-enabled',{own:false}],['outer-disabled',{outer:true}],['both-disabled',{inner:true}],['outer-enabled',{outer:false}],['restored',{inner:false}]];
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const name of ['inherit','collapsible-override']){
  const page=await browser.newPage({viewport:{width:600,height:700}}),errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.goto(`http://127.0.0.1:4199/pressable-fieldset.html?style=${style}&mode=${mode}&case=${name}`);
  await page.waitForFunction(()=>typeof window.updatePressableFieldset==='function');const phases=[];
  for(const [op,patch] of operations){await page.evaluate(p=>window.updatePressableFieldset(p),patch);await settle(page);
   phases.push({op,state:await read(page)});
  }
  if(errors.length)throw Error(`${style}/${mode}/${name}: ${errors.join('; ')}`);
  await page.locator('[data-testid="legend-accordion"]').click();
  await page.evaluate(()=>window.updatePressableFieldset({own:true}));await settle(page);
  const keyboard=[await page.evaluate(()=>document.activeElement?.getAttribute('data-testid'))];
  await page.keyboard.press('Tab');keyboard.push(await page.evaluate(()=>document.activeElement?.getAttribute('data-testid')));
  if(JSON.stringify(keyboard)!==JSON.stringify(['legend-accordion','legend-collapsible']))throw Error(`ARIA-disabled native Tab order: ${keyboard}`);
  const callbacks=[];
  for(const probe of ['standalone','item-own','item-root','group-own','group-root']){
   const button=page.locator(`[data-probe="${probe}"]`);await button.click();await settle(page);
   callbacks.push(await button.evaluate(button=>({name:button.dataset.probe,pressed:button.getAttribute('aria-pressed')==='true',disabled:button.disabled})));
  }
  reports.push({style,mode,name,phases,callbacks,keyboard});await page.close();console.log(`${style}/${mode}/${name}: captured`);
 }
 const paths=['upstream/base/accordion.tsx','upstream/base/collapsible.tsx','upstream/base/toggle.tsx','upstream/base/dialog.tsx','upstream/base/field.tsx','upstream/base/toggle-group.tsx',
  'reference/node_modules/@base-ui/react/internals/use-button/useButton.js','reference/node_modules/@base-ui/react/utils/useFocusableWhenDisabled.js',
  'reference/node_modules/@base-ui/react/accordion/trigger/AccordionTrigger.js','reference/node_modules/@base-ui/react/collapsible/trigger/CollapsibleTrigger.js',
  'reference/node_modules/@base-ui/react/toggle/Toggle.js','reference/node_modules/@base-ui/react/toggle-group/ToggleGroup.js','reference/pressable-fieldset.html','reference/pressable-fieldset.tsx','reference/capture-pressable-fieldset.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async file=>[file,createHash('sha256').update(await fs.readFile(path.join(repo,file))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/pressable-fieldset-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(`${reports.length} official native button/FieldSet scenes / ${reports.reduce((count,report)=>count+report.phases.length,0)} states`);
}finally{await browser?.close();await server.close();}
