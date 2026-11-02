// Actual pinned Base tabs: source-generated interaction expectations and matching layout captures.
import assert from "node:assert/strict";import fs from "node:fs/promises";import path from "node:path";
import {createServer} from "vite";import {chromium} from "playwright-core";
const root=import.meta.dirname,out=path.join(root,'../artifacts'),server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});let browser;
const settle=p=>p.evaluate(async()=>{await document.fonts.ready;for(let i=0;i<3;i++){await Promise.all(document.getAnimations().filter(a=>a.effect?.getComputedTiming().iterations!==Infinity).map(a=>a.finished.catch(()=>{})));await new Promise(r=>requestAnimationFrame(r));}});
const reading=p=>p.evaluate(()=>({focused:document.activeElement?.getAttribute('data-testid'),selected:[...document.querySelectorAll('[role="tab"][aria-selected="true"]')].map(n=>n.dataset.testid),panels:[...document.querySelectorAll('[role="tabpanel"]')].filter(n=>!n.hidden).map(n=>n.dataset.testid),events:[...window.tabsState.events]}));
try {
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});const page=await browser.newPage({viewport:{width:640,height:520},deviceScaleFactor:1}),errors=[],scenes=[],cases=[];page.on('pageerror',e=>errors.push(e.message));
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const orientation of ['horizontal','vertical']) {
  await page.goto(`http://127.0.0.1:4185/?scene=tabs&style=${style}&mode=${mode}&orientation=${orientation}`);await settle(page);
  const nodes=await page.evaluate(()=>[...document.querySelectorAll('[data-testid]')].map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return {id:n.dataset.testid,box:{x:b.x,y:b.y,width:b.width,height:b.height},role:n.getAttribute('role'),selected:n.getAttribute('aria-selected'),disabled:n.getAttribute('aria-disabled'),tabIndex:n.tabIndex,fontSize:s.fontSize,weight:s.fontWeight,color:s.color,background:s.backgroundColor,border:s.borderColor,shadow:s.boxShadow,radius:s.borderTopLeftRadius};}));
  await page.mouse.move(635,515);await page.screenshot({path:path.join(out,`browser-tabs-${style}-${mode}-${orientation}.png`)});
  await page.getByTestId('default-account').focus();const keyboard=[];
  for(const target of ['default-panel-account','default-action-account','line-account']){await page.keyboard.press('Tab');await settle(page);const focused=await page.evaluate(()=>document.activeElement?.dataset.testid);assert.equal(focused,target);keyboard.push(focused);}
  scenes.push({style,mode,orientation,nodes,keyboard});
 }
 for(const kind of ['manual','auto','controlled','veto','implicit','explicit-disabled','null','all-disabled'])for(const rtl of [false,true]) {
  await page.goto(`http://127.0.0.1:4185/?scene=tabs&kind=${kind}&rtl=${rtl?1:0}`);await settle(page);const steps=[{action:'initial',...(await reading(page))}];const entry=await page.evaluate(()=>[...document.querySelectorAll('[role=tab]')].find(n=>n.dataset.testid.startsWith('default-')&&n.tabIndex===0)?.dataset.testid??null);
  await page.getByTestId('default-account').focus();await settle(page);
  for(const key of [rtl?'ArrowLeft':'ArrowRight',rtl?'ArrowLeft':'ArrowRight','End','Enter','Home','Space']) {await page.keyboard.press(key);await settle(page);steps.push({action:key,...(await reading(page))});}
  await page.getByTestId('disable').click();await settle(page);steps.push({action:'disable',...(await reading(page))});
  await page.getByTestId('remove').click();await settle(page);steps.push({action:'remove',...(await reading(page))});
  cases.push({kind,rtl,entry,steps});
 }
 const focusCases=[];
 for(const kind of ['manual','disabled-memory','active-focus','remove-focused','disable-focused','all-disabled']) {
  await page.goto(`http://127.0.0.1:4185/?scene=tabs&kind=${kind==='all-disabled'?'all-disabled':'manual'}`);await settle(page);const steps=[];
  const record=async action=>{steps.push({action,...(await reading(page)),tabs:await page.evaluate(()=>[...document.querySelectorAll('[role=tab]')].filter(n=>n.dataset.testid.startsWith('default-')).map(n=>({id:n.dataset.testid,tabIndex:n.tabIndex})))});};
  await record('initial');await page.getByTestId('default-account').focus();await record('focus-account');
  if(kind==='manual'||kind==='disabled-memory'||kind==='active-focus'||kind==='remove-focused'){await page.keyboard.press('ArrowRight');await settle(page);await record('next');}
  if(kind==='disabled-memory'){await page.keyboard.press('ArrowRight');await settle(page);await record('next');}
  if(kind==='active-focus'){await page.getByTestId('default-account').focus();await settle(page);await record('focus-account');}
  if(kind==='remove-focused'||kind==='disable-focused'){await page.getByTestId(kind==='remove-focused'?'remove':'disable').evaluate(n=>n.click());await settle(page);await record(kind==='remove-focused'?'remove':'disable');}
  else {await page.keyboard.press('Tab');await settle(page);await record('leave');await page.keyboard.press('Shift+Tab');await settle(page);await record('return');}
  focusCases.push({kind,steps});
 }
 await fs.writeFile(path.join(root,'../tests/fixtures/tabs-browser-focus.json'),JSON.stringify(focusCases,null,2)+'\n');
 assert.deepEqual(errors,[]);await fs.writeFile(path.join(out,'browser-tabs.json'),JSON.stringify(scenes,null,2)+'\n');await fs.writeFile(path.join(root,'../tests/fixtures/tabs-browser-transactions.json'),JSON.stringify(cases,null,2)+'\n');
 console.log(`${scenes.length} real Tabs layouts; ${cases.length} source transaction sequences / ${cases.reduce((n,c)=>n+c.steps.length,0)} state readings`);
}finally{await browser?.close();await server.close();}
