// Independent measured reference for the explicitly corrected upstream cache defect.
// Controlled value cycles happen ONLY in this reference harness, never native code or App.
import fs from 'node:fs/promises';import path from 'node:path';import {createHash} from 'node:crypto';
import './generate-slider.mjs';import {createServer} from 'vite';import {chromium} from 'playwright-core';
const root=import.meta.dirname,repo=path.resolve(root,'..');
const server=await createServer({root,configFile:path.join(root,'vite.config.mjs'),server:{host:'127.0.0.1',port:4264,strictPort:true}});
let browser;
async function settle(page){await page.evaluate(async()=>{await document.fonts.ready;await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
 await Promise.allSettled(document.getAnimations().filter(a=>a.effect?.getTiming().iterations!==Infinity).map(a=>a.finished));
 await new Promise(r=>requestAnimationFrame(r));});}
async function read(page){return page.evaluate(()=>{
 const root=document.querySelector('[data-testid=slider]'),track=root.querySelector('[data-slot=slider-track]'),range=root.querySelector('[data-slot=slider-range]');
 const box=e=>{const b=e.getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height};};
 window.__recoveryIdentity??={map:new WeakMap(),next:0};
 const id=e=>{const d=window.__recoveryIdentity;if(!d.map.has(e))d.map.set(e,++d.next);return d.map.get(e);};
 return {root:box(root),control:box(track.parentElement),track:box(track),range:box(range),owner:id(root),
  props:window.sliderRecoveryProps(),events:window.sliderRecoveryEvents(),
  thumbs:[...root.querySelectorAll('[data-slot=slider-thumb]')].map(t=>({
   box:box(t),positionPercent:t.style.getPropertyValue('--position'),visibility:getComputedStyle(t).visibility,
   now:Number(t.querySelector('input').getAttribute('aria-valuenow')),identity:id(t.querySelector('input')),
  }))};
});}
function geometry(s){return Object.fromEntries(['root','control','track','range'].map(k=>[k,s[k]]).concat([['thumbs',s.thumbs.map(({box,positionPercent,visibility,now})=>({box,positionPercent,visibility,now}))]]));}
function sameGeometry(a,b,label){
 for(const k of ['root','control','track','range'])for(const f of ['x','y','width','height'])if(Math.abs(a[k][f]-b[k][f])>0.025)throw Error(label+'/'+k+'.'+f+' changed before any recovery');
 if(a.thumbs.length!==b.thumbs.length)throw Error(label+' thumb count changed');
 for(let i=0;i<a.thumbs.length;i++){
  for(const f of ['x','y','width','height'])if(Math.abs(a.thumbs[i].box[f]-b.thumbs[i].box[f])>0.025)throw Error(label+' thumb geometry changed');
  for(const f of ['visibility','now'])if(a.thumbs[i][f]!==b.thumbs[i][f])throw Error(label+' thumb '+f+' changed');
 }
}
try{
 await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 for(const matrix of ['lifecycle','projection']){
  const cases=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-'+matrix+'-cases.json'),'utf8'));
  const original=JSON.parse(await fs.readFile(path.join(repo,'tests/fixtures/slider-'+matrix+'-browser.json'),'utf8'));
  const reports=[];let interventions=0;
  for(const style of ['nova','vega'])for(const mode of ['light','dark'])for(const spec of cases){
   const page=await browser.newPage({viewport:{width:600,height:400}}),errors=[];
   page.on('pageerror',e=>errors.push(e.message));
   await page.goto('http://127.0.0.1:4264/slider-recovery.html?'+new URLSearchParams({style,mode,matrix,case:spec.name}));
   await page.waitForFunction(()=>typeof window.updateSliderRecovery==='function');
   const baseline=original.reports.find(r=>r.style===style&&r.mode===mode&&r.name===spec.name);
   const phases=[];let sawZero=false,previousRecovery=false;
   for(const [index,change]of [{label:'initial'},...spec.changes].entries()){
    const {label,...patch}=change;if(index)await page.evaluate(p=>window.updateSliderRecovery(p),patch);
    await settle(page);let state=await read(page),recovery=null;
    if(!previousRecovery)sameGeometry(state,baseline.phases[index].state,[matrix,style,mode,spec.name,label].join('/'));
    const vertical=state.props.orientation==='vertical',axis=vertical?state.control.height:state.control.width;
    if(axis===0)sawZero=true;
    const hidden=state.thumbs.filter(t=>t.visibility==='hidden'&&Number.isFinite(t.now));
    if(sawZero&&axis>0&&hidden.length){
     const originalValue=structuredClone(state.props.value),before=structuredClone(state),temporary=[];
     const values=Array.isArray(originalValue)?originalValue:[originalValue];
     const magnitude=Math.max(1,Math.abs(state.props.min),Math.abs(state.props.max),...values.map(Math.abs));
     const cycle=Array.isArray(originalValue)?
      [values.map(n=>n*.5),values.map(n=>n*.5+magnitude*.25)]:
      [state.thumbs[0].now<=state.props.min?state.props.max:state.props.min];
     for(const value of cycle){await page.evaluate(value=>window.updateSliderRecovery({value}),value);await settle(page);temporary.push(await read(page));}
     await page.evaluate(value=>window.updateSliderRecovery({value}),originalValue);await settle(page);state=await read(page);
     if(state.owner!==before.owner||JSON.stringify(state.thumbs.map(t=>t.identity))!==JSON.stringify(before.thumbs.map(t=>t.identity)))throw Error('Reference recovery remounted inputs');
     if(JSON.stringify(state.props.value)!==JSON.stringify(originalValue)||state.events.length)throw Error('Reference did not restore exact authored property or emitted events');
     if(state.thumbs.some(t=>t.visibility==='hidden'))throw Error('Official value-driven remeasurement did not restore all finite thumbs');
     for(let ordinal=0;ordinal<before.thumbs.length;ordinal++){
      const a=before.thumbs[ordinal],b=state.thumbs[ordinal];
      if(a.visibility!=='hidden'&&(a.positionPercent!==b.positionPercent||
       ['x','y','width','height'].some(k=>a.box[k]!==b.box[k])))throw Error('Reference intervention changed a previously finite cache');
     }
     recovery={kind:'reference_only_controlled_value_cycle',before,temporary,restored:structuredClone(state),restored_value:originalValue,preserved_owner_and_input_ids:true,preserved_previously_finite_positions:true};
     previousRecovery=true;interventions++;
    }
    let frame=null;if(recovery){frame='artifacts/browser-slider-recovery-'+[matrix,style,mode,spec.name,label].join('-')+'.png';await page.screenshot({path:path.join(repo,frame)});}
    phases.push({op:label,frame,state:geometry(state),reference_recovery:recovery});
   }
   if(errors.length)throw Error(spec.name+': '+errors.join('; '));reports.push({style,mode,name:spec.name,phases});await page.close();
  }
  const paths=['upstream/base/slider.tsx','upstream/styles/nova.css','upstream/styles/vega.css',
   'tests/fixtures/slider-'+matrix+'-cases.json','tests/fixtures/slider-'+matrix+'-browser.json',
   'reference/slider-recovery.html','reference/slider-recovery.tsx','reference/capture-slider-recovery.mjs',
   'reference/generate-slider.mjs','reference/generate.mjs','reference/registry-base.mjs','reference/vite.config.mjs',
   'reference/package-lock.json','reference/cn.ts','upstream/themes.ts','assets/Inter.ttf',
   ...['root/SliderRoot.mjs','control/SliderControl.mjs','thumb/SliderThumb.mjs','indicator/SliderIndicator.mjs','track/SliderTrack.mjs'].map(p=>'reference/node_modules/@base-ui/react/slider/'+p)];
  const sources=Object.fromEntries(await Promise.all(paths.map(async p=>[p,createHash('sha256').update(await fs.readFile(path.join(repo,p))).digest('hex')])));
  await fs.writeFile(path.join(repo,'tests/fixtures/slider-recovery-'+matrix+'-browser.json'),JSON.stringify({
   browser:await browser.version(),scope:'Counterfactual geometry reference: official wrapper unchanged; only this validation harness cycles and restores controlled value to invalidate an unusable cache without remounting or changing observer lifetime. Original literal defect oracle remains unchanged.',
   sources,interventions,reports},null,2)+'\n');
  console.log(matrix+': '+reports.length+' scenes / '+reports.reduce((n,r)=>n+r.phases.length,0)+' states / '+interventions+' explicitly recorded reference-only recoveries');
 }
}finally{await browser?.close();await server.close();}
