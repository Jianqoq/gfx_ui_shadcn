// Real native listbox scrolling in the pinned official NativeSelect exports.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname;
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs')});
let browser;
try {
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 const cases=[['nova-default','nova','default',false],['nova-small','nova','sm',false],['vega-default','vega','default',false],['vega-small','vega','sm',false],['grouped','nova','default',true],['two-groups','nova','default',true],['empty','nova','default',false],['short','nova','default',false],['large-row','nova','default',false],['scale125','nova','default',false],['scale2','nova','default',false]];
 for(const [name,style,size,grouped] of cases) {
  const page=await browser.newPage({viewport:{width:760,height:540},deviceScaleFactor:name==='scale125'?1.25:name==='scale2'?2:1});
  await page.goto(`http://127.0.0.1:4185/?scene=native-selects&style=${style}&mode=light&case=multiple`);
  await page.locator('select').waitFor();await page.evaluate(()=>document.fonts.ready);
  const spec={name,style,size,multiple:true,nodes:[]};
  const rows=Array.from({length:name==='empty'?0:12},(_,i)=>({id:`row-${i}`,value:`${i}`,text:i===7?'Hidden':`Option ${String(i+1).padStart(2,'0')}`,disabled:i===4,hidden:i===7}));
  if(name==='short'||name==='large-row')rows.splice(0,rows.length,...['Apple','Banana','Cherry'].map((text,i)=>({id:['a','b','c'][i],value:['a','b','c'][i],text})));
  if(name==='large-row')for(const row of rows)row.font_size=80;
  spec.nodes=name==='two-groups'?[{id:'group',label:'First group',options:rows.slice(0,6)},{id:'group2',label:'Second group',options:rows.slice(6)}]:grouped?[{id:'group',label:'Group label',options:rows.slice(0,6)},...rows.slice(6)]:rows;
  await page.locator('select').evaluate((select,spec)=>{
   select.__captureScrollPending=false;select.__captureScrollEnd=0;
   select.addEventListener('scroll',()=>{select.__captureScrollPending=true;});
   select.addEventListener('scrollend',()=>{select.__captureScrollPending=false;select.__captureScrollEnd=performance.now();});
   const option=select.options[0].cloneNode();option.removeAttribute('selected');option.removeAttribute('label');
   const make=n=>{const o=option.cloneNode();o.text=n.text;o.value=n.value;o.disabled=!!n.disabled;o.hidden=!!n.hidden;o.dataset.testid=n.id;if(n.font_size)o.style.fontSize=n.font_size+'px';return o;};
   select.replaceChildren(...spec.nodes.map(n=>{if(!n.options)return make(n);const group=document.createElement('optgroup');group.dataset.slot='native-select-optgroup';group.className=option.className;group.label=n.label;group.append(...n.options.map(make));return group;}));
   select.dataset.size=spec.size;select.parentElement.dataset.size=spec.size;select.selectedIndex=spec.nodes.length?0:-1;
  },spec);
  await page.locator('select').focus();
  const read=()=>page.locator('select').evaluate(s=>{const b=s.getBoundingClientRect(),c=getComputedStyle(s);return {index:s.selectedIndex,values:Array.from(s.selectedOptions).map(o=>o.value),scroll:s.scrollTop,content:s.scrollHeight,viewport:s.clientHeight,box:{width:b.width,height:b.height},padding:c.padding,rows:Array.from(s.options).map(o=>{const r=o.getBoundingClientRect();return {id:o.dataset.testid,top:r.y-b.y,height:r.height,selected:o.selected};})};});
  const phases=[];
  const capture=async op=>{
   // Native keyboard scrolling is outside document.getAnimations(); await its real render timeline.
   await page.evaluate(async()=>{
    getComputedStyle(document.querySelector('select')).boxShadow;
    await Promise.all(document.getAnimations().map(a=>a.finished));
    const s=document.querySelector('select');let previous=null,stable=0;
    const start=performance.now(),deadline=start+2500;
    while(true){
     await new Promise(resolve=>requestAnimationFrame(resolve));
     const current=[s.scrollTop,s.clientHeight,s.scrollHeight].join(',');
     stable=current===previous?stable+1:0;previous=current;
     const now=performance.now();
     // Integer scrollTop can stay unchanged for several easing frames on a 1-2px motion.
     // Prefer actual scrollend; a no-scroll key still needs an event-free settle window.
     if(stable>=5&&!s.__captureScrollPending&&(s.__captureScrollEnd>=start||now-start>=400))break;
     if(now>deadline)throw new Error('Native select scrolling did not settle');
    }
   });
   phases.push({op,state:await read()});
  };
  await capture('initial');
  for(const key of ['End','Home','ArrowUp','ArrowRight','ArrowLeft','ArrowDown','ArrowDown','ArrowDown','ArrowDown','End','Control+ArrowUp','Shift+Home','PageDown','PageDown','PageDown','PageDown','PageUp','PageUp','PageUp','PageUp']) {await page.keyboard.press(key);await capture(key);}
  for(const index of [5,11,0]){await page.locator('select').evaluate((s,i)=>s.selectedIndex=i,index);await capture(`index-${index}`);}
  for(const offset of [100,0,12,10000,-1,3.75]){await page.locator('select').evaluate((s,o)=>s.scrollTop=o,offset);await capture(`scroll-${offset}`);}
  await page.keyboard.press('h');await capture('h');
  if(name==='short')for(const op of ['coalesce-clear-index','coalesce-clear-value','coalesce-first-index']) {
   await page.locator('select').evaluate((s,op)=>{s.scrollTop=0;s.selectedIndex=2;if(op==='coalesce-clear-index')s.selectedIndex=-1;else if(op==='coalesce-clear-value')s.value='missing';else s.selectedIndex=0;},op);
   await capture(op);
  }
  reports.push({spec,phases});await page.close();
 }
 const hash=async file=>createHash('sha256').update(await fs.readFile(path.join(root,file))).digest('hex');
 await fs.writeFile(path.join(root,'../tests/fixtures/native-select-scroll-browser.json'),JSON.stringify({browser:browser.version(),source_sha256:await hash('../upstream/base/native-select.tsx'),host_sha256:await hash('native-selects.tsx'),capture_sha256:await hash('capture-native-select-scroll.mjs'),reports},null,2)+'\n');
 console.log(JSON.stringify(reports.map(r=>({case:r.spec.name,states:r.phases.map(p=>({op:p.op,...p.state,rows:undefined}))})),null,2));
}finally{await browser?.close();await server.close();}
