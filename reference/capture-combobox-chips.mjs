import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{port:4208,strictPort:true}});let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));});}
async function read(page){return page.evaluate(()=>{
 const box=element=>{const b=element.getBoundingClientRect();return{x:b.x,y:b.y,width:b.width,height:b.height};};
 const input=document.querySelector('[data-testid=input]'),chips=document.querySelector('[data-testid=chips]');
 const paint=element=>{const s=getComputedStyle(element);return{background:s.backgroundColor,color:s.color,opacity:s.opacity,borderColor:s.borderColor,borderRadius:s.borderRadius,borderWidth:s.borderWidth,shadow:s.boxShadow,outline:s.outline,outlineOffset:s.outlineOffset,fontSize:s.fontSize,lineHeight:s.lineHeight,fontWeight:s.fontWeight,padding:s.padding,gap:s.gap};};
 return {...JSON.parse(document.querySelector('[data-testid=state]').textContent),focused:document.activeElement?.getAttribute('data-testid')??document.activeElement?.getAttribute('data-slot')??null,
  chips:{box:box(chips),role:chips.getAttribute('role'),padding:getComputedStyle(chips).padding,paint:paint(chips)},
  input:{box:box(input),paint:paint(input),value:input.value,disabled:input.disabled,readOnly:input.readOnly,selectionStart:input.selectionStart,selectionEnd:input.selectionEnd},
  values:[...document.querySelectorAll('[data-slot=combobox-chip]')].map(element=>({name:element.getAttribute('data-testid'),box:box(element),paint:paint(element),remove:element.querySelector('button')?{box:box(element.querySelector('button')),paint:paint(element.querySelector('button'))}:null,text:element.textContent,removeDisabled:element.querySelector('button')?.disabled??null}))};
 });}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const direction of ['ltr','rtl']){
  const page=await browser.newPage({viewport:{width:900,height:650}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:4208/combobox-chips.html?style=${style}&mode=${mode}&direction=${direction}`);await page.getByTestId('input').waitFor();
  const phases=[],record=async op=>{await settle(page);phases.push({op,state:await read(page)});};
  const command=async name=>{await page.evaluate(name=>window.chipsCommand(name),name);await settle(page);};
  const previous=direction==='rtl'?'ArrowRight':'ArrowLeft',next=direction==='rtl'?'ArrowLeft':'ArrowRight';
  await record('initial');await page.getByTestId('input').focus();await record('focus-input');
  await page.keyboard.press(previous);await record('previous-last');await page.keyboard.press(previous);await record('previous-first');await page.keyboard.press(next);await record('next-last');
  await page.keyboard.press('Delete');await record('delete-last-chip');await page.keyboard.press('Enter');await record('return-to-input');await page.keyboard.press('Backspace');await record('empty-backspace');
  await command('reset');await page.getByTestId('input').focus();await page.keyboard.press(previous);await page.keyboard.press('q');await record('character-handoff');
  await command('reset');await page.getByTestId('chip-Apple').locator('[data-slot=combobox-chip-remove]').click();await record('pointer-remove-first');
  await command('reset');await command('veto');await page.getByTestId('chip-Apple').locator('[data-slot=combobox-chip-remove]').click();await record('cancelled-remove');
  await command('reset');await command('readonly');await page.getByTestId('input').focus();await page.keyboard.press('Backspace');await record('readonly-backspace');
  await command('reset');await command('disabled');await record('disabled');
  await command('reset');await command('narrow');await record('narrow-wrap');
  const state=op=>phases.find(phase=>phase.op===op).state;
  const expect=(condition,message)=>{if(!condition)throw Error(`${style}/${mode}/${direction}: ${message}`);};
  expect(state('previous-last').focused==='chip-Blueberry','previous key must focus the final chip');
  expect(state('previous-first').focused==='chip-Apple','previous key must focus the preceding chip');
  expect(state('delete-last-chip').focused==='chip-Apple'&&JSON.stringify(state('delete-last-chip').value)==='["Apple"]','Delete must remove the focused chip and retain the preceding focus');
  expect(state('character-handoff').focused==='input'&&state('character-handoff').query==='q','the first typed character must survive chip-to-input focus handoff');
  expect(state('empty-backspace').value.length===0&&state('empty-backspace').chips.role===null,'empty selection must remove the toolbar role');
  expect(state('cancelled-remove').value.length===2&&state('cancelled-remove').focused==='input','vetoed pointer removal must preserve values and restore input focus');
  expect(state('readonly-backspace').value.length===2&&state('readonly-backspace').input.readOnly,'read-only input must preserve chips');
  expect(state('disabled').input.disabled,'disabled Root must disable the real input');
  expect(state('narrow-wrap').chips.box.width===140&&state('narrow-wrap').chips.box.height>state('initial').chips.box.height,'native CSS flow must wrap at the requested width');
  if(errors.length)throw Error(errors.join('; '));
  const frame=`artifacts/browser-combobox-chips-${style}-${mode}-${direction}.png`;await page.screenshot({path:path.join(repo,frame)});
  reports.push({style,mode,direction,phases,frame,frameSha256:createHash('sha256').update(await fs.readFile(path.join(repo,frame))).digest('hex')});await page.close();console.log(`${style}/${mode}/${direction}: ${phases.length} chip states`);
 }
 const names=['reference/combobox-chips.html','reference/combobox-chips.tsx','reference/capture-combobox-chips.mjs','reference/document-theme.ts','upstream/base/combobox.tsx','upstream/styles/nova.css','upstream/styles/vega.css','reference/generate.mjs','reference/generated/reference.css','reference/package-lock.json','reference/vite.config.mjs','assets/Inter.ttf','reference/node_modules/@base-ui/react/direction-provider/DirectionProvider.mjs','reference/node_modules/@base-ui/react/internals/direction-context/DirectionContext.mjs',
 ...['chips/ComboboxChips.mjs','chip/ComboboxChip.mjs','chip-remove/ComboboxChipRemove.mjs','input/ComboboxInput.mjs','root/ComboboxRoot.mjs','store.mjs'].map(name=>'reference/node_modules/@base-ui/react/combobox/'+name)];
 const sources=Object.fromEntries(await Promise.all(names.map(async name=>[name,createHash('sha256').update(await fs.readFile(path.join(repo,name))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/combobox-chips-browser.json'),JSON.stringify({browser:await browser.version(),scope:'controlled multi-chip keyboard, pointer, veto, availability and wrapping; Source evidence only',sources,reports},null,2)+'\n');
}finally{await browser?.close();await server.close();}
