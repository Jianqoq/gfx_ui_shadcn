// Observe the untouched official exports through actual Chromium native popup input.
import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname;
const cases=JSON.parse(await fs.readFile(path.join(root,'../tests/fixtures/native-select-cases.json'),'utf8'));
const scenes=cases.filter(c=>!c.multiple).map(spec=>({name:spec.name,spec,ops:['Alt+ArrowDown','ArrowDown','ArrowDown','ArrowUp','End','Home','PageDown','PageUp','b','Escape','Space','ArrowDown','Enter']}));
for(const key of ['Enter','Space','F4','Alt+ArrowUp','Alt+ArrowDown','Shift+Space','Control+Space','Shift+B','Shift+F4'])
 scenes.push({name:'opener-'+key,spec:cases[0],ops:[key,'Escape']});
for(const key of ['Tab','Shift+Tab','Enter','Escape','Alt+ArrowUp','Alt+ArrowDown','outside','blur','Space','F4'])
 scenes.push({name:'close-'+key,spec:cases[0],ops:['Alt+ArrowDown','ArrowDown',key,'Escape']});
scenes.push({name:'popup-modifiers',spec:cases[0],ops:['Alt+ArrowDown','ArrowRight','ArrowLeft','Control+ArrowDown','Shift+ArrowDown','Escape']});
scenes.push({name:'popup-hidden-typeahead',spec:cases.find(c=>c.name==='hidden-first'),ops:['ArrowDown','Alt+ArrowDown','a','Escape']});
for(const [name,ops] of [['typed-space',['b','Space','a']],['typing-preserved',['b','Enter','Escape','a']],['popup-typing-isolated',['b','Enter','c','Escape','a']],['typing-reset-on-blur',['b','blur','focus','a']]])scenes.push({name,spec:cases[0],ops});
const long={name:'long',nodes:Array.from({length:26},(_,i)=>({id:'row-'+i,value:String(i),text:'Option '+String(i+1).padStart(2,'0'),disabled:i===4,hidden:i===7}))};
scenes.push({name:'long-pages',spec:long,replace:true,ops:['Alt+ArrowDown','PageDown','PageDown','PageUp','End','ArrowDown','Home','o','Escape']});
for(const op of ['disable-owner','multiple-owner','disable-b','remove-b','value-c','value-a'])scenes.push({name:'mutation-'+op,spec:cases[0],mutation:true,ops:['Alt+ArrowDown','ArrowDown',op,'Escape']});
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});let browser;
try{
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const version=await (await browser.newBrowserCDPSession()).send('Browser.getVersion');
 const reports=[];
 for(const scene of scenes){
  const page=await browser.newPage({viewport:{width:760,height:540},deviceScaleFactor:1});
  const cdp=await page.context().newCDPSession(page);
  await page.goto(`http://127.0.0.1:4185/?scene=native-selects&style=nova&mode=light&case=${scene.replace?'single-default':scene.spec.name}`,{waitUntil:'load'});
  await page.locator('select').waitFor();await page.evaluate(()=>document.fonts.ready);
  if(scene.replace)await page.locator('select').evaluate((s,nodes)=>{
   const original=s.options[0].cloneNode();original.removeAttribute('selected');original.removeAttribute('label');
   s.replaceChildren(...nodes.map(n=>{const o=original.cloneNode();o.text=n.text;o.value=n.value;o.dataset.testid=n.id;o.disabled=!!n.disabled;o.hidden=!!n.hidden;return o;}));
  },scene.spec.nodes);
  await page.locator('select').evaluate(s=>{window.__popupEvents=[];for(const kind of ['input','change'])s.addEventListener(kind,()=>window.__popupEvents.push({kind,value:s.value,index:s.selectedIndex,values:[...s.selectedOptions].map(o=>o.value),open:s.matches(':open')}));});
  await page.mouse.move(700,400);await page.locator('select').focus();
  const phases=[];
  const record=async op=>{
   await page.evaluate(async()=>{await Promise.all(document.getAnimations().map(a=>a.finished));await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});
   const state=await page.locator('select').evaluate(s=>({value:s.value,index:s.selectedIndex,values:[...s.selectedOptions].map(o=>o.value),open:s.matches(':open'),focused:s===document.activeElement,events:window.__popupEvents}));
   const tree=await cdp.send('Accessibility.getFullAXTree');
   const combo=tree.nodes.find(n=>n.role?.value==='combobox'&&!n.ignored);
   state.caption=combo?.value?.value||'';state.active=null;
   const popup=tree.nodes.find(n=>n.role?.value==='MenuListPopup'&&!n.ignored);
   const backend=popup?.properties?.find(p=>p.name==='activedescendant')?.value?.relatedNodes?.[0]?.backendDOMNodeId;
   if(state.open&&backend){const {node}=await cdp.send('DOM.describeNode',{backendNodeId:backend});const at=node.attributes?.indexOf('data-testid');state.active=at>=0?node.attributes[at+1]:null;}
   let frame;
   if(scene.name==='single-default'){
    frame=`artifacts/browser-native-select-popup-${scene.name}-${phases.length}.png`;
    await page.screenshot({path:path.join(root,'..',frame)});
   }
   phases.push({op,state,...(frame?{frame}:{})});
  };
  await record('initial');
  for(const op of scene.ops){
   if(scene.mutation&&['disable-owner','multiple-owner','disable-b','remove-b','value-c','value-a'].includes(op))await page.locator('select').evaluate((s,op)=>{if(op==='disable-owner')s.disabled=true;if(op==='multiple-owner')s.multiple=true;if(op==='disable-b')s.options[1].disabled=true;if(op==='remove-b')s.options[1].remove();if(op==='value-c')s.value='c';if(op==='value-a')s.value='a';},op);
   else if(op==='blur')await page.locator('select').evaluate(s=>s.blur());
   else if(op==='focus')await page.locator('select').focus();
   else if(op==='outside')await page.mouse.click(700,400);
   else await page.keyboard.press(op);
   await record(op);
  }
  reports.push({name:scene.name,spec:scene.spec,mutation:!!scene.mutation,phases});
  if(scene.name==='single-default')assert(reports.at(-1).phases.some(p=>p.state.open&&p.state.caption==='Banana'&&p.state.value==='a'));
  await page.close();
 }
 const hash=async name=>createHash('sha256').update(await fs.readFile(path.join(root,name))).digest('hex');
 const mutation_reports=reports.filter(r=>r.mutation);
 const report={browser:version,case_sha256:await hash('../tests/fixtures/native-select-cases.json'),source_sha256:await hash('../upstream/base/native-select.tsx'),host_sha256:await hash('native-selects.tsx'),capture_sha256:await hash('capture-native-select-popup.mjs'),reports:reports.filter(r=>!r.mutation),mutation_reports};
 await fs.writeFile(path.join(root,'../tests/fixtures/native-select-popup-browser.json'),JSON.stringify(report,null,2)+'\n');
 console.log(`${reports.length} actual native popup scenes / ${reports.reduce((n,r)=>n+r.phases.length,0)} states`);
 for(const r of mutation_reports)console.log(JSON.stringify({name:r.name,phases:r.phases.map(p=>({op:p.op,...p.state}))}));
 for(const name of ['single-default','hidden-first','selected-disabled','empty','all-disabled','long-pages']){
  const r=reports.find(r=>r.name===name);console.log(JSON.stringify({name,phases:r.phases.map(p=>({op:p.op,open:p.state.open,value:p.state.value,caption:p.state.caption,active:p.state.active,events:p.state.events.length}))}));
 }
}finally{await browser?.close();await server.close();}
