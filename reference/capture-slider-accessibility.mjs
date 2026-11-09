import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import './generate-slider.mjs';
import {createServer} from 'vite';
import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{host:'127.0.0.1',port:4262,strictPort:true}});
const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-accessibility-cases.json'),'utf8'));
let browser;
async function settle(page){await page.evaluate(async()=>{
 await document.fonts.ready;
 await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
 await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));
 await new Promise(r=>requestAnimationFrame(r));
});}
async function read(page){
 return page.evaluate(()=>{
  const root=document.querySelector('[data-testid=slider]');
  const ids=(e,key)=>[...new Set((e.getAttribute(key)??'').split(/\s+/).filter(id=>id&&document.getElementById(id)))];
  const data=e=>({label:e.getAttribute('aria-label')??'',labels:ids(e,'aria-labelledby'),descriptions:ids(e,'aria-describedby')});
  const box=e=>{const b=e.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
  return {...window.__sliderAccessibilityState(),root:{...data(root),box:box(root),role:root.getAttribute('role')},
   labels:Object.fromEntries(['label-a','label-b','desc-a','desc-b'].map(id=>[id,document.getElementById(id).textContent])),
   entries:[...new FormData(document.querySelector('[data-testid=form]'))],
   thumbs:[...root.querySelectorAll('[data-slot=slider-thumb]')].map(t=>{const input=t.querySelector('input');
    return {...data(input),now:Number(input.getAttribute('aria-valuenow')),text:input.getAttribute('aria-valuetext'),
     disabled:input.disabled,focused:document.activeElement===input,box:box(t)};})};
 });
}
async function ax(page,cdp){
 const {root}=await cdp.send('DOM.getDocument');
 const {nodeId}=await cdp.send('DOM.querySelector',{nodeId:root.nodeId,selector:'[data-testid=slider]'});
 const {nodeIds}=await cdp.send('DOM.querySelectorAll',{nodeId,selector:'input'});
 const result=[];
 for(const target of [nodeId,...nodeIds]){
  const tree=await cdp.send('Accessibility.getPartialAXTree',{nodeId:target,fetchRelatives:false});
  for(const n of tree.nodes.filter(n=>['group','slider'].includes(n.role?.value)))
   result.push({role:n.role.value,name:n.name?.value??'',description:n.description?.value??'',ignored:n.ignored});
 }
 return result;
}
try{
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const reports=[];
 for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
  const page=await browser.newPage({viewport:{width:600,height:400}}),errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  const cdp=await page.context().newCDPSession(page);
  await page.goto('http://127.0.0.1:4262/slider-accessibility.html?'+new URLSearchParams({style,mode,case:spec.name}));
  await page.waitForFunction(()=>typeof window.__sliderAccessibilityPatch==='function');
  await page.mouse.move(580,380); await settle(page);
  await page.evaluate(()=>document.querySelector('[data-testid=slider] input:not(:disabled)')?.focus({focusVisible:true}));
  const phases=[];
  for(const op of [{label:'initial'},...spec.changes]){
   if(op.patch)await page.evaluate(p=>window.__sliderAccessibilityPatch(p),op.patch);
   await settle(page);
   const frame='artifacts/browser-slider-accessibility-'+[style,mode,spec.name,op.label].join('-')+'.png';
   await page.screenshot({path:path.join(repo,frame)});
   phases.push({op:op.label,frame,state:await read(page),browser_ax:await ax(page,cdp)});
  }
  if(errors.length)throw Error(spec.name+': '+errors.join('; '));
  reports.push({style,mode,name:spec.name,phases});await page.close();
  console.log(style+'/'+mode+'/'+spec.name+': captured');
 }
 const paths=['upstream/base/slider.tsx','upstream/styles/nova.css','upstream/styles/vega.css','tests/fixtures/slider-accessibility-cases.json',
 'reference/slider-accessibility.html','reference/slider-accessibility.tsx','reference/capture-slider-accessibility.mjs','reference/generate-slider.mjs',
 'reference/generate.mjs','reference/registry-base.mjs','reference/vite.config.mjs','reference/package-lock.json','reference/cn.ts','upstream/themes.ts','assets/Inter.ttf',
 ...['root/SliderRoot.mjs','control/SliderControl.mjs','thumb/SliderThumb.mjs','indicator/SliderIndicator.mjs','track/SliderTrack.mjs'].map(p=>'reference/node_modules/@base-ui/react/slider/'+p),
 'reference/node_modules/@base-ui/utils/useValueAsRef.mjs'];
 const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
 await fs.writeFile(path.join(repo,'tests/fixtures/slider-accessibility-browser.json'),JSON.stringify({browser:await browser.version(),sources,reports},null,2)+'\n');
 console.log(reports.length+' source scenes / '+reports.reduce((n,r)=>n+r.phases.length,0)+' states');
}finally{await browser?.close();await server.close();}
